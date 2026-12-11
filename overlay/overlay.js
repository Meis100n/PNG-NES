(() => {
  "use strict";

  const $ = (id) => document.getElementById(id);
  const stage = $("stage");
  const SCENES = ["live", "starting", "brb", "ending"];
  const queryScene = new URLSearchParams(location.search).get("scene") || "live";
  const scene = SCENES.includes(queryScene) ? queryScene : "live";

  let state = null;
  let chatSignature = "";
  let lastCover = "";
  let packSignature = "";
  let lastAccent = "";
  let voiceFromEvents = false;
  let voiceState = { talking: false, shout: false, level: -90, micEnabled: true };

  for (const name of SCENES) {
    $(name).classList.toggle("hidden", name !== scene);
  }

  function viewport() {
    // OBS can create the CEF browser with a 0×0 viewport while the source is
    // hidden. Fall back to the canvas size instead of scaling the stage to 0.
    const width =
      window.innerWidth ||
      document.documentElement.clientWidth ||
      document.body?.clientWidth ||
      1920;
    const height =
      window.innerHeight ||
      document.documentElement.clientHeight ||
      document.body?.clientHeight ||
      1080;
    return { width, height };
  }

  function fit() {
    const { width, height } = viewport();
    const scale = Math.max(0.05, Math.min(width / 1920, height / 1080));
    stage.style.transform = `scale(${scale})`;
    stage.style.left = `${Math.max(0, (width - 1920 * scale) / 2)}px`;
    stage.style.top = `${Math.max(0, (height - 1080 * scale) / 2)}px`;
  }
  window.addEventListener("resize", fit);
  window.addEventListener("pageshow", fit);
  document.addEventListener("visibilitychange", fit);
  fit();

  function href(url) {
    return /^https?:\/\//i.test(url) ? url : `https://${url}`;
  }

  function colorWithAlpha(color, alpha) {
    const hex = /^#([0-9a-f]{6})$/i.exec(String(color || "").trim());
    if (!hex) return `rgba(9, 13, 18, ${alpha})`;
    const value = parseInt(hex[1], 16);
    const r = (value >> 16) & 255;
    const g = (value >> 8) & 255;
    const b = value & 255;
    const a = Math.max(0, Math.min(1, Number(alpha)));
    return `rgba(${r}, ${g}, ${b}, ${a})`;
  }

  function renderSocials(el, socials) {
    if (!el) return;
    el.innerHTML = "";
    const items = (socials || []).filter((s) => s.label && s.url);
    if (!items.length) {
      el.classList.add("hidden");
      return;
    }
    el.classList.remove("hidden");
    for (const social of items) {
      const link = document.createElement("a");
      link.className = "chip";
      link.textContent = social.label;
      link.href = href(social.url);
      link.target = "_blank";
      link.rel = "noreferrer";
      el.appendChild(link);
    }
  }

  const DEFAULT_LAYOUT = {
    brand: { visible: true, x: 68, y: 38, width: 360, height: 84 },
    socials: { visible: true, x: 1252, y: 38, width: 600, height: 44 },
    chat: { visible: true, x: 1454, y: 180, width: 404, height: 724 },
    now: { visible: true, x: 70, y: 924, width: 680, height: 92 },
    starting: { visible: true, x: 300, y: 190, width: 1320, height: 700 },
    brb: { visible: true, x: 300, y: 190, width: 1320, height: 700 },
    ending: { visible: true, x: 300, y: 190, width: 1320, height: 700 },
  };

  function layoutBox(state, key) {
    return (state.layout && state.layout[key]) || DEFAULT_LAYOUT[key];
  }

  function applyBox(element, box, forceDisplay) {
    if (!element || !box) return;
    element.style.left = `${box.x}px`;
    element.style.top = `${box.y}px`;
    element.style.width = `${box.width}px`;
    element.style.height = `${box.height}px`;
    if (forceDisplay) {
      element.style.display = box.visible === false ? "none" : "";
    }
  }

  function renderLayout(state) {
    applyBox(document.querySelector(".brand"), layoutBox(state, "brand"), true);
    applyBox($("live-socials"), layoutBox(state, "socials"), true);
    applyBox($("chat"), layoutBox(state, "chat"));
    applyBox($("now"), layoutBox(state, "now"));
    applyBox(
      document.querySelector("#starting .screen-content"),
      layoutBox(state, "starting"),
      true,
    );
    applyBox(
      document.querySelector("#brb .screen-content"),
      layoutBox(state, "brb"),
      true,
    );
    applyBox(
      document.querySelector("#ending .screen-content"),
      layoutBox(state, "ending"),
      true,
    );
  }

  function renderZone(state) {
    const zone = $("zone");
    const config = state.zone || {};
    document.documentElement.style.setProperty("--zone-x", `${config.x ?? 70}px`);
    document.documentElement.style.setProperty(
      "--zone-width",
      `${config.width ?? 680}px`,
    );
    renderZoneArt(config, state.accent);
    const hasPack = !!(state.pack && state.pack.emotions && state.pack.emotions.length);
    if (!hasPack || config.visible === false) {
      zone.classList.add("hidden");
      return;
    }
    zone.classList.remove("hidden");
    zone.classList.toggle("frame-off", !config.enabled);
    zone.style.left = `${config.x}px`;
    zone.style.top = `${config.y}px`;
    zone.style.width = `${config.width}px`;
    zone.style.height = `${config.height}px`;
  }

  function renderZoneArt(config, accent) {
    const art = document.querySelector(".zone-art");
    if (!art) return;
    const w = Math.max(100, Number(config.width) || 680);
    const h = Math.max(100, Number(config.height) || 720);
    const a = /^#[0-9a-f]{6}$/i.test(accent || "") ? accent : "#3dd6c4";
    const c = 36;
    const sw = 4;
    art.setAttribute("viewBox", `0 0 ${w} ${h}`);
    art.innerHTML = `
      <rect x="1" y="1" width="${w - 2}" height="${h - 2}" rx="24" fill="none" stroke="${a}" stroke-opacity=".55" stroke-width="2"/>
      <rect x="8" y="8" width="${w - 16}" height="${h - 16}" rx="16" fill="none" stroke="#ffffff" stroke-opacity=".045" stroke-width="1"/>
      <path d="M 10 ${c + 12} V ${c - 10} Q 10 10 ${c - 10} 10 H ${c + 12}" fill="none" stroke="${a}" stroke-width="${sw}" stroke-linecap="round"/>
      <path d="M ${w - c - 12} 10 H ${w - c + 10} Q ${w - 10} 10 ${w - 10} ${c - 10} V ${c + 12}" fill="none" stroke="${a}" stroke-width="${sw}" stroke-linecap="round"/>
      <path d="M 10 ${h - c - 12} V ${h - c + 10} Q 10 ${h - 10} ${c - 10} ${h - 10} H ${c + 12}" fill="none" stroke="${a}" stroke-width="${sw}" stroke-linecap="round"/>
      <path d="M ${w - c - 12} ${h - 10} H ${w - c + 10} Q ${w - 10} ${h - 10} ${w - 10} ${h - c + 10} V ${h - c - 12}" fill="none" stroke="${a}" stroke-width="${sw}" stroke-linecap="round"/>
    `;
  }

  function packSrc(relative) {
    return (
      "/pack/" +
      String(relative || "")
        .split("/")
        .map(encodeURIComponent)
        .join("/")
    );
  }

  function preloadPack(pack) {
    if (!pack || !pack.emotions) return;
    const signature = pack.id || "";
    if (signature === packSignature) return;
    packSignature = signature;
    for (const emotion of pack.emotions) {
      for (const relative of [emotion.idle, emotion.talk]) {
        const image = new Image();
        image.src = packSrc(relative);
      }
    }
  }

  function renderCharacter(state) {
    const pack = state.pack;
    if (!pack || !pack.emotions || !pack.emotions.length) {
      $("zone").classList.add("hidden");
      return;
    }
    preloadPack(pack);

    const shouted = !!(voiceState.shout && pack.shout && pack.shout.enabled);
    const emotionKey = shouted ? pack.shout.emotion : state.emotion;
    const emotion =
      pack.emotions.find((item) => item.key === emotionKey) ||
      pack.emotions.find((item) => item.key === pack.defaultEmotion) ||
      pack.emotions[0];
    if (!emotion) return;

    const talking = !!(voiceState.talking || voiceState.shout);
    const src = packSrc(talking ? emotion.talk : emotion.idle);
    const image = $("character-img");
    if (image.dataset.src !== src) {
      image.dataset.src = src;
      image.classList.remove("loaded");
      image.src = src;
    }

    const character = state.character || {};
    const scale = Math.max(0.5, Math.min(2, Number(character.scale) || 1));
    const layer = $("character-layer");
    layer.style.setProperty("--char-scale", String(scale));
    const breathe = $("character-breathe");
    const period = Math.max(1500, Math.min(8000, Number(character.breathingPeriodMs) || 3500));
    breathe.classList.toggle("is-breathing", !!character.breathing);
    breathe.style.setProperty("--char-breath-ms", `${period}ms`);
  }

  function renderChat(state) {
    const panel = $("chat");
    if (!state.chatEnabled) {
      panel.classList.add("hidden");
      return;
    }
    panel.classList.remove("hidden");

    const status = $("chat-status");
    status.textContent = state.chatConnected ? "live" : "offline";
    status.classList.toggle("on", !!state.chatConnected);

    const messages = state.chat || [];
    const signature = `${state.chatConnected}:${messages
      .map((message) => message.id)
      .join(",")}`;
    const box = $("chat-messages");
    if (signature === chatSignature) return;
    chatSignature = signature;
    box.innerHTML = "";

    if (!messages.length) {
      const empty = document.createElement("div");
      empty.className = "chat-empty";
      empty.textContent = state.chatConnected
        ? "Сообщений пока нет."
        : "Укажи Twitch-канал в панели, чтобы читать чат.";
      box.appendChild(empty);
      return;
    }

    for (const message of messages) {
      const row = document.createElement("div");
      row.className = "msg";
      const user = document.createElement("span");
      user.className = "msg-user";
      user.textContent = message.user;
      user.style.color = /^#[0-9a-fA-F]{3,8}$/.test(message.color)
        ? message.color
        : "var(--accent)";
      const text = document.createElement("span");
      text.className = "msg-text";
      text.textContent = message.text;
      row.appendChild(user);
      row.appendChild(text);
      box.appendChild(row);
    }
    box.scrollTop = box.scrollHeight;
  }

  function formatTime(ms) {
    const total = Math.max(0, Math.floor(ms / 1000));
    const minutes = Math.floor(total / 60);
    const seconds = total % 60;
    return `${minutes}:${String(seconds).padStart(2, "0")}`;
  }

  function currentPosition(state) {
    const now = state.nowPlaying || {};
    if (!now.playing) return now.positionMs || 0;
    const position = (now.positionMs || 0) + (Date.now() - (now.fetchedAt || Date.now()));
    return now.durationMs
      ? Math.min(position, now.durationMs)
      : Math.max(0, position);
  }

  function renderNow(state) {
    const card = $("now");
    if (!state.nowPlayingEnabled) {
      card.classList.add("hidden");
      return;
    }
    card.classList.remove("hidden");
    renderNowArt(state);

    const now = state.nowPlaying || {};
    const playing = !!now.playing && !!now.title;
    const title = playing ? now.title : "Ничего не играет";
    const artist = playing ? now.artist || "" : "Dotify";
    $("np-title").textContent = title;
    $("np-artist").textContent = artist;

    const cover = playing ? now.cover || "" : "";
    if (cover !== lastCover) {
      lastCover = cover;
      const image = $("np-cover-img");
      image.classList.remove("loaded");
      image.onload = () => image.classList.add("loaded");
      image.onerror = () => image.classList.remove("loaded");
      if (cover) {
        image.src = cover;
      } else {
        image.removeAttribute("src");
      }
    }

    updateNowProgress();
  }

  function renderNowArt(state) {
    const art = document.querySelector(".now-art");
    if (!art) return;
    const w = Math.max(220, Number(state.layout?.now?.width) || 680);
    art.setAttribute("viewBox", `0 0 ${w} 92`);
    const bg = document.getElementById("now-bg");
    if (bg) bg.setAttribute("width", String(w - 2));
    const track = document.getElementById("np-svg-track");
    if (track) track.setAttribute("width", String(Math.max(0, w - 32)));
    const fill = document.getElementById("np-fill-svg");
    if (fill) {
      fill.setAttribute(
        "fill",
        /^#[0-9a-f]{6}$/i.test(state.accent || "") ? state.accent : "#3dd6c4",
      );
    }
  }

  function updateNowProgress() {
    if (!state) return;
    const now = state.nowPlaying || {};
    const playing = !!now.playing && !!now.title;
    const position = playing ? currentPosition(state) : 0;
    const duration = playing ? now.durationMs || 0 : 0;
    const percent = duration ? Math.min(100, (position / duration) * 100) : 0;
    $("np-fill").style.width = `${percent}%`;
    $("np-time").textContent = playing
      ? `${formatTime(position)} / ${formatTime(duration)}`
      : "—";
    const svgFill = document.getElementById("np-fill-svg");
    if (svgFill) {
      const w = Math.max(220, Number(state.layout?.now?.width) || 680);
      svgFill.setAttribute("width", ((w - 32) * percent / 100).toFixed(1));
    }
  }

  function formatCountdown(ms) {
    const total = Math.max(0, Math.floor(ms / 1000));
    const days = Math.floor(total / 86400);
    const hours = Math.floor((total % 86400) / 3600);
    const minutes = Math.floor((total % 3600) / 60);
    const seconds = total % 60;
    if (days > 0) return `${days}д ${String(hours).padStart(2, "0")}:${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
    if (hours > 0) return `${String(hours).padStart(2, "0")}:${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
    return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
  }

  function renderStarting(state) {
    const config = state.starting || {};
    $("start-title").textContent = config.title || "Скоро начнём";
    $("start-subtitle").textContent = config.subtitle || "";
    $("start-subtitle").classList.toggle("hidden", !config.subtitle);
    $("start-message").textContent = config.message || "";
    $("start-message").classList.toggle("hidden", !config.message);
    renderSocials($("start-socials"), state.socials);

    const counter = $("start-countdown");
    if (!config.startsAt) {
      counter.classList.add("hidden");
      return;
    }
    const target = new Date(config.startsAt).getTime();
    if (Number.isNaN(target)) {
      counter.classList.add("hidden");
      return;
    }
    counter.classList.remove("hidden");
    const diff = target - Date.now();
    counter.textContent = diff > 0 ? formatCountdown(diff) : "НАЧИНАЕМ";
  }

  function renderBrb(state) {
    const config = state.brb || {};
    $("brb-title").textContent = config.title || "Перерыв";
    $("brb-message").textContent = config.message || "";
    $("brb-message").classList.toggle("hidden", !config.message);
    renderSocials($("brb-socials"), state.socials);

    const counter = $("brb-countdown");
    if (!state.brbEndsAt) {
      counter.classList.add("hidden");
      return;
    }
    counter.classList.remove("hidden");
    const diff = state.brbEndsAt - Date.now();
    counter.textContent = diff > 0 ? formatCountdown(diff) : "СКОРО";
  }

  function renderEnding(state) {
    const config = state.ending || {};
    $("end-title").textContent = config.title || "Спасибо за стрим!";
    $("end-message").textContent = config.message || "";
    $("end-message").classList.toggle("hidden", !config.message);
    renderSocials($("end-socials"), state.socials);
  }

  function apply(next) {
    state = next;
    if (!state) return;
    const svg = state.graphicsMode === "svg";
    document.documentElement.classList.toggle("graphics-svg", svg);
    document.documentElement.classList.toggle("graphics-css", !svg);
    document.documentElement.dataset.design = state.design || "glass";
    const panelOpacity = Math.max(0, Math.min(1, Number(state.panelOpacity ?? 0.8)));
    const borderOpacity = Math.max(0, Math.min(1, Number(state.borderOpacity ?? 0.09)));
    const accent = state.accent || "#3dd6c4";
    document.documentElement.style.setProperty("--accent", accent);
    document.documentElement.style.setProperty("--panel-solid", state.panelColor || "#090d12");
    document.documentElement.style.setProperty("--ink", state.textColor || "#e8ecf3");
    document.documentElement.style.setProperty("--muted", state.mutedColor || "#93a0b4");
    document.documentElement.style.setProperty(
      "--glass",
      colorWithAlpha(state.panelColor || "#090d12", panelOpacity),
    );
    document.documentElement.style.setProperty(
      "--glass-2",
      colorWithAlpha(state.panelColor || "#090d12", Math.min(1, panelOpacity + 0.08)),
    );
    document.documentElement.style.setProperty(
      "--line",
      colorWithAlpha(state.borderColor || "#ffffff", borderOpacity),
    );

    if (accent !== lastAccent) {
      lastAccent = accent;
      const version = encodeURIComponent(accent);
      for (const image of document.querySelectorAll(".screen-art")) {
        const base = (image.getAttribute("src") || "").split("?")[0];
        if (base) image.src = `${base}?v=${version}`;
      }
    }

    $("live-title").textContent = state.live?.title || "STREAM";
    $("live-subtitle").textContent = state.live?.subtitle || "";
    $("live-subtitle").classList.toggle("hidden", !state.live?.subtitle);
    renderSocials($("live-socials"), state.socials);

    if (!voiceFromEvents && state.voice) {
      voiceState = state.voice;
    }
    renderLayout(state);
    renderZone(state);
    renderCharacter(state);
    renderChat(state);
    renderNow(state);
    renderStarting(state);
    renderBrb(state);
    renderEnding(state);
  }

  function tick() {
    if (!state) return;
    fit();
    if (scene === "starting") renderStarting(state);
    if (scene === "brb") renderBrb(state);
    if (scene === "live") updateNowProgress();
  }

  if (window.__INITIAL_STATE__) {
    apply(window.__INITIAL_STATE__);
  }

  const characterImage = $("character-img");
  characterImage.addEventListener("load", () => characterImage.classList.add("loaded"));
  characterImage.addEventListener("error", () => characterImage.classList.remove("loaded"));

  let stateStreamDropped = false;
  const source = new EventSource("/events");
  source.onopen = () => {
    // If the PNG-NES server restarted while OBS kept this page open, reload
    // once the stream is available again so the browser source cannot stay
    // stuck on a stale or blank document.
    if (stateStreamDropped) location.reload();
  };
  source.onerror = () => {
    stateStreamDropped = true;
  };
  source.onmessage = (event) => {
    try {
      apply(JSON.parse(event.data));
    } catch {
      /* ignore malformed frame */
    }
  };

  const voiceSource = new EventSource("/voice");
  voiceSource.onmessage = (event) => {
    try {
      voiceState = JSON.parse(event.data);
      voiceFromEvents = true;
      if (state) renderCharacter(state);
    } catch {
      /* ignore malformed frame */
    }
  };

  setInterval(tick, 500);
})();
