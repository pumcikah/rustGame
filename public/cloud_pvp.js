/*
 * ASHVEIL Cloud Multiplayer Plugin (Zero-Setup MQTT 3.1.1 over WSS)
 * Works on static GitLab Pages with zero backend servers to deploy.
 * Sends ONLY game callsigns, room codes, 4-Vessel pacts, and turn actions (zero personal info).
 */
(function () {
  "use strict";

  const BROKERS = (window.ASHVEIL_BROKERS && window.ASHVEIL_BROKERS.length)
    ? window.ASHVEIL_BROKERS
    : [
        "wss://broker.hivemq.com:8884/mqtt",
        "wss://test.mosquitto.org:8081/mqtt",
        "wss://broker.emqx.io:8084/mqtt",
      ];

  const TOPIC_PREFIX = "ashveil_game_v1";
  const ROOMS_WILDCARD = TOPIC_PREFIX + "/rooms/+";
  const te = new TextEncoder();
  const td = new TextDecoder();

  let ws = null;
  let brokerIdx = 0;
  let brokerStatus = 0; // 0 = connecting, 1 = online, 2 = reconnecting
  let clientId = "ashveil_" + Math.random().toString(36).slice(2, 10);
  let pktId = 1;
  let rxBuf = new Uint8Array(0);
  let pingTimer = null;
  let reconnectTimer = null;

  // Live Room Browser map: code -> { host, vessel, code, status, seenAt }
  const rooms = new Map();
  // Queued events for Rust WASM: strings like "CONNECTED|...", "MSG|...", "DISCONNECTED|..."
  const eventQueue = [];

  // Active room session
  let role = null; // "host" | "client" | null
  let roomCode = "";
  let hostName = "Duelist";
  let vesselName = "Kurogane";
  let peerLinked = false;
  let beaconTimer = null;
  let joinRetryTimer = null;

  function nextPktId() {
    pktId = (pktId % 65534) + 1;
    return pktId;
  }

  function encodeVarInt(n) {
    const out = [];
    do {
      let b = n % 128;
      n = Math.floor(n / 128);
      if (n > 0) b |= 128;
      out.push(b);
    } while (n > 0);
    return out;
  }

  function encodeStr(str) {
    const bytes = te.encode(str);
    const out = new Uint8Array(2 + bytes.length);
    out[0] = (bytes.length >> 8) & 0xff;
    out[1] = bytes.length & 0xff;
    out.set(bytes, 2);
    return out;
  }

  function concatBytes(parts) {
    let total = 0;
    for (const p of parts) total += p.length;
    const out = new Uint8Array(total);
    let off = 0;
    for (const p of parts) {
      out.set(p, off);
      off += p.length;
    }
    return out;
  }

  function sendPacket(typeByte, bodyBytes) {
    if (!ws || ws.readyState !== WebSocket.OPEN) return false;
    const rem = new Uint8Array(encodeVarInt(bodyBytes.length));
    const pkt = concatBytes([new Uint8Array([typeByte]), rem, bodyBytes]);
    ws.send(pkt);
    return true;
  }

  function mqttConnect() {
    const proto = encodeStr("MQTT");
    const hdr = new Uint8Array([4, 0x02, 0, 30]); // v3.1.1, CleanSession, KeepAlive 30s
    const cid = encodeStr(clientId);
    sendPacket(0x10, concatBytes([proto, hdr, cid]));
  }

  function mqttSubscribe(topic) {
    const id = nextPktId();
    const idBytes = new Uint8Array([(id >> 8) & 0xff, id & 0xff]);
    const tBytes = encodeStr(topic);
    const qos = new Uint8Array([0]);
    return sendPacket(0x82, concatBytes([idBytes, tBytes, qos]));
  }

  function mqttUnsubscribe(topic) {
    const id = nextPktId();
    const idBytes = new Uint8Array([(id >> 8) & 0xff, id & 0xff]);
    const tBytes = encodeStr(topic);
    return sendPacket(0xa2, concatBytes([idBytes, tBytes]));
  }

  function mqttPublish(topic, payload, retain) {
    const tBytes = encodeStr(topic);
    const pBytes = te.encode(payload);
    const flags = retain ? 0x31 : 0x30; // QoS 0
    return sendPacket(flags, concatBytes([tBytes, pBytes]));
  }

  function handlePublish(topic, payload) {
    // 1. Global Room Browser updates
    if (topic.startsWith(TOPIC_PREFIX + "/rooms/")) {
      const code = topic.slice((TOPIC_PREFIX + "/rooms/").length).trim();
      if (!payload || !payload.trim()) {
        rooms.delete(code);
        return;
      }
      const parts = payload.split("|");
      if (parts.length >= 4) {
        const hName = parts[0];
        const vName = parts[1];
        const rCode = parts[2];
        const st = parts[3];
        const ts = parseInt(parts[4] || "0", 10) || Date.now();
        // Ignore stale retained entries older than 18s or full rooms
        if (st !== "OPEN" || Math.abs(Date.now() - ts) > 18000) {
          rooms.delete(rCode);
        } else {
          rooms.set(rCode, {
            host: hName,
            vessel: vName,
            code: rCode,
            seenAt: Date.now(),
          });
        }
      }
      return;
    }

    // 2. Active Duel channel messages
    if (!role || !roomCode) return;
    const expectedTopic =
      TOPIC_PREFIX + "/duel/" + roomCode + (role === "host" ? "/to_host" : "/to_client");
    if (topic !== expectedTopic) return;

    if (role === "host" && payload.startsWith("CLOUD_JOIN|")) {
      if (!peerLinked) {
        const guest = payload.slice("CLOUD_JOIN|".length) || "Challenger";
        peerLinked = true;
        clearHostBeacon();
        mqttPublish(TOPIC_PREFIX + "/duel/" + roomCode + "/to_client", "CLOUD_ACK|" + hostName, false);
        eventQueue.push("CONNECTED|" + guest);
      } else {
        // Re-ack in case client's retry arrived before ack landed
        mqttPublish(TOPIC_PREFIX + "/duel/" + roomCode + "/to_client", "CLOUD_ACK|" + hostName, false);
      }
      return;
    }

    if (role === "client" && payload.startsWith("CLOUD_ACK|")) {
      if (!peerLinked) {
        peerLinked = true;
        if (joinRetryTimer) {
          clearInterval(joinRetryTimer);
          joinRetryTimer = null;
        }
        eventQueue.push("CONNECTED|" + roomCode);
      }
      return;
    }

    if (payload === "CLOUD_LEAVE") {
      if (peerLinked) {
        peerLinked = false;
        eventQueue.push("DISCONNECTED|Opponent left the room.");
      }
      return;
    }

    eventQueue.push("MSG|" + payload);
  }

  function processRxBuffer() {
    while (rxBuf.length >= 2) {
      const hdr = rxBuf[0];
      let mult = 1;
      let remLen = 0;
      let idx = 1;
      let completeVarInt = false;
      while (idx < rxBuf.length && idx <= 4) {
        const b = rxBuf[idx++];
        remLen += (b & 127) * mult;
        mult *= 128;
        if ((b & 128) === 0) {
          completeVarInt = true;
          break;
        }
      }
      if (!completeVarInt) return;
      const totalLen = idx + remLen;
      if (rxBuf.length < totalLen) return;

      const body = rxBuf.subarray(idx, totalLen);
      rxBuf = rxBuf.subarray(totalLen);

      const pktType = hdr & 0xf0;
      if (pktType === 0x20) {
        // CONNACK
        if (body.length >= 2 && body[1] === 0) {
          brokerStatus = 1;
          mqttSubscribe(ROOMS_WILDCARD);
          // Re-subscribe active duel channel if reconnected
          if (role && roomCode) {
            const subTopic =
              TOPIC_PREFIX + "/duel/" + roomCode + (role === "host" ? "/to_host" : "/to_client");
            mqttSubscribe(subTopic);
          }
        }
      } else if (pktType === 0x30) {
        // PUBLISH
        if (body.length >= 2) {
          const tLen = (body[0] << 8) | body[1];
          let pos = 2 + tLen;
          if (pos <= body.length) {
            const topic = td.decode(body.subarray(2, pos));
            const qos = (hdr >> 1) & 0x03;
            if (qos > 0) pos += 2; // skip packet id
            const payload = td.decode(body.subarray(pos));
            handlePublish(topic, payload);
          }
        }
      }
    }
  }

  function connectBroker() {
    if (ws && (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING)) {
      return;
    }
    if (reconnectTimer) {
      clearTimeout(reconnectTimer);
      reconnectTimer = null;
    }
    brokerStatus = 0;
    const url = BROKERS[brokerIdx % BROKERS.length];
    try {
      ws = new WebSocket(url, "mqtt");
      ws.binaryType = "arraybuffer";
    } catch (e) {
      brokerStatus = 2;
      brokerIdx = (brokerIdx + 1) % BROKERS.length;
      reconnectTimer = setTimeout(connectBroker, 2500);
      return;
    }

    ws.onopen = function () {
      rxBuf = new Uint8Array(0);
      mqttConnect();
      if (pingTimer) clearInterval(pingTimer);
      pingTimer = setInterval(function () {
        if (ws && ws.readyState === WebSocket.OPEN) {
          ws.send(new Uint8Array([0xc0, 0x00])); // PINGREQ
        }
      }, 20000);
    };

    ws.onmessage = function (ev) {
      const chunk = new Uint8Array(ev.data);
      rxBuf = concatBytes([rxBuf, chunk]);
      processRxBuffer();
    };

    ws.onerror = function () {
      brokerStatus = 2;
    };

    ws.onclose = function () {
      if (pingTimer) {
        clearInterval(pingTimer);
        pingTimer = null;
      }
      brokerStatus = 2;
      brokerIdx = (brokerIdx + 1) % BROKERS.length;
      reconnectTimer = setTimeout(connectBroker, 2500);
    };
  }

  function publishHostBeacon() {
    if (role !== "host" || !roomCode || peerLinked || brokerStatus !== 1) return;
    const payload = [hostName, vesselName, roomCode, "OPEN", Date.now()].join("|");
    mqttPublish(TOPIC_PREFIX + "/rooms/" + roomCode, payload, true);
  }

  function clearHostBeacon() {
    if (beaconTimer) {
      clearInterval(beaconTimer);
      beaconTimer = null;
    }
    if (roomCode && brokerStatus === 1) {
      mqttPublish(TOPIC_PREFIX + "/rooms/" + roomCode, "", true);
    }
  }

  function leaveSession() {
    if (joinRetryTimer) {
      clearInterval(joinRetryTimer);
      joinRetryTimer = null;
    }
    if (role && roomCode && brokerStatus === 1) {
      const outTopic =
        TOPIC_PREFIX + "/duel/" + roomCode + (role === "host" ? "/to_client" : "/to_host");
      const inTopic =
        TOPIC_PREFIX + "/duel/" + roomCode + (role === "host" ? "/to_host" : "/to_client");
      mqttPublish(outTopic, "CLOUD_LEAVE", false);
      if (role === "host") clearHostBeacon();
      mqttUnsubscribe(inTopic);
    }
    role = null;
    roomCode = "";
    peerLinked = false;
  }

  window.addEventListener("beforeunload", leaveSession);

  function readRustStr(ptr, len) {
    if (!len) return "";
    return td.decode(new Uint8Array(wasm_memory.buffer, ptr, len));
  }

  function writeRustStr(str, ptr, cap) {
    const bytes = te.encode(str);
    const n = Math.min(bytes.length, cap);
    new Uint8Array(wasm_memory.buffer, ptr, n).set(bytes.subarray(0, n));
    return n;
  }

  function registerPlugin(importObject) {
    importObject.env.ashveil_net_init = function () {
      connectBroker();
    };

    importObject.env.ashveil_net_status = function () {
      return brokerStatus;
    };

    importObject.env.ashveil_net_host = function (codePtr, codeLen, hostPtr, hostLen, vesPtr, vesLen) {
      if (brokerStatus !== 1) {
        connectBroker();
        return 0;
      }
      leaveSession();
      roomCode = readRustStr(codePtr, codeLen).trim().toUpperCase();
      hostName = readRustStr(hostPtr, hostLen).replace(/[|\n\r]/g, "") || "Duelist";
      vesselName = readRustStr(vesPtr, vesLen).replace(/[|\n\r]/g, "") || "Kurogane";
      role = "host";
      peerLinked = false;
      eventQueue.length = 0;

      mqttSubscribe(TOPIC_PREFIX + "/duel/" + roomCode + "/to_host");
      publishHostBeacon();
      beaconTimer = setInterval(publishHostBeacon, 3500);
      return 1;
    };

    importObject.env.ashveil_net_update_beacon = function (hostPtr, hostLen, vesPtr, vesLen) {
      if (role !== "host") return;
      hostName = readRustStr(hostPtr, hostLen).replace(/[|\n\r]/g, "") || hostName;
      vesselName = readRustStr(vesPtr, vesLen).replace(/[|\n\r]/g, "") || vesselName;
    };

    importObject.env.ashveil_net_join = function (codePtr, codeLen, guestPtr, guestLen) {
      if (brokerStatus !== 1) {
        connectBroker();
        return 0;
      }
      leaveSession();
      roomCode = readRustStr(codePtr, codeLen).trim().toUpperCase();
      const guest = readRustStr(guestPtr, guestLen).replace(/[|\n\r]/g, "") || "Challenger";
      if (!roomCode) return 0;
      role = "client";
      peerLinked = false;
      eventQueue.length = 0;

      mqttSubscribe(TOPIC_PREFIX + "/duel/" + roomCode + "/to_client");
      const sendJoin = function () {
        if (role !== "client" || peerLinked) return;
        mqttPublish(TOPIC_PREFIX + "/duel/" + roomCode + "/to_host", "CLOUD_JOIN|" + guest, false);
      };
      setTimeout(sendJoin, 180);
      let tries = 0;
      joinRetryTimer = setInterval(function () {
        tries += 1;
        if (peerLinked || role !== "client" || tries > 8) {
          clearInterval(joinRetryTimer);
          joinRetryTimer = null;
          if (!peerLinked && role === "client") {
            eventQueue.push("DISCONNECTED|Room " + roomCode + " did not respond.");
          }
          return;
        }
        sendJoin();
      }, 750);
      return 1;
    };

    importObject.env.ashveil_net_send = function (msgPtr, msgLen) {
      if (!role || !roomCode || brokerStatus !== 1) return 0;
      const msg = readRustStr(msgPtr, msgLen);
      const outTopic =
        TOPIC_PREFIX + "/duel/" + roomCode + (role === "host" ? "/to_client" : "/to_host");
      return mqttPublish(outTopic, msg, false) ? 1 : 0;
    };

    importObject.env.ashveil_net_leave = function () {
      leaveSession();
    };

    importObject.env.ashveil_net_poll_event = function (bufPtr, bufCap) {
      if (eventQueue.length === 0) return 0;
      const ev = eventQueue.shift();
      return writeRustStr(ev, bufPtr, bufCap);
    };

    importObject.env.ashveil_net_get_rooms = function (bufPtr, bufCap) {
      const now = Date.now();
      const lines = [];
      for (const [code, info] of rooms.entries()) {
        if (now - info.seenAt > 15000) {
          rooms.delete(code);
          continue;
        }
        // Don't list our own room when we are hosting
        if (role === "host" && code === roomCode) continue;
        lines.push([info.host, info.vessel, info.code].join("|"));
      }
      if (lines.length === 0) return 0;
      return writeRustStr(lines.join("\n"), bufPtr, bufCap);
    };
  }

  miniquad_add_plugin({
    register_plugin: registerPlugin,
    version: 1,
    name: "ashveil_cloud_pvp",
  });
})();
