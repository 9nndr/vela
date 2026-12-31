// Vela Obsidian Aurora UI — connects directly to `window.VelaHost.dispatch` (Rust core)
const bridge = {
  call(payload) {
    try {
      if (window.VelaHost && typeof window.VelaHost.dispatch === "function") {
        return JSON.parse(window.VelaHost.dispatch(JSON.stringify(payload)));
      }
    } catch (e) {
      console.warn("VelaHost dispatch failed", e);
    }
    return null;
  },
  isNative() {
    return !!(window.VelaHost && window.VelaHost.isNativeReady && window.VelaHost.isNativeReady());
  }
};

const LYRICS_SOURCES = [
  { id: "LRCRED", label: "LRCRed", detail: "Apple Music timings by recording", wordSynced: true },
  { id: "BETTER_LYRICS", label: "BetterLyrics", detail: "Apple Music TTML, word by word", wordSynced: true },
  { id: "BETTER_LYRICS_PORTATO", label: "BetterLyrics Portato", detail: "QQ Music karaoke timings", wordSynced: true },
  { id: "LYRICS_PLUS", label: "LyricsPlus", detail: "Syllable-synced community mirrors", wordSynced: true },
  { id: "BINI_LYRICS", label: "Bini Lyrics", detail: "Binimum Apple Music TTML", wordSynced: true },
  { id: "PAXSENIX", label: "Paxsenix", detail: "Apple Music syllable & line sync", wordSynced: true },
  { id: "YOULYPLUS", label: "YouLyPlus", detail: "Multi-server KPoe word sync", wordSynced: true },
  { id: "UNISON", label: "Unison", detail: "Listener-contributed word sync", wordSynced: true },
  { id: "SIMP_MUSIC", label: "SimpMusic", detail: "Matched by video ID", wordSynced: true },
  { id: "LRCLIB", label: "LRCLIB", detail: "Line-synced & plain lyrics", wordSynced: false },
  { id: "KUGOU", label: "KuGou", detail: "Line-synced, strong outside English", wordSynced: false },
  { id: "YOUTUBE_MUSIC", label: "YouTube Music", detail: "Official plain lyrics tab", wordSynced: false }
];

const TRACKS = [
  { id: "v1", title: "Midnight Drift", artist: "Luma", album: "Obsidian Sessions", dur: "3:42", grad: "linear-gradient(135deg,#4f72ff,#14c89e)" },
  { id: "v2", title: "Velvet Orbit", artist: "Nadir", album: "Solar Echoes", dur: "4:08", grad: "linear-gradient(135deg,#ff8e72,#7c9cff)" },
  { id: "v3", title: "Glass Rain", artist: "Sora & Kaito", album: "Afterglow", dur: "3:19", grad: "linear-gradient(135deg,#38e4ae,#1e3a8a)" },
  { id: "v4", title: "Nocturne 09", artist: "Ayla", album: "Quiet Hours", dur: "2:57", grad: "linear-gradient(135deg,#8b5cf6,#ec4899)" },
  { id: "v5", title: "Horizon Pulse", artist: "Tarik", album: "Mirage", dur: "3:51", grad: "linear-gradient(135deg,#06b6d4,#6366f1)" },
  { id: "v6", title: "Amber Lights", artist: "Hana", album: "Cityline", dur: "3:33", grad: "linear-gradient(135deg,#f59e0b,#ef4444)" }
];

const SAMPLE_LYRICS = [
  { agent: "a", words: [{ t: "Across" }, { t: "the" }, { t: "midnight" }, { t: "sky" }, { t: "(glowing)", bg: true }] },
  { agent: "a", words: [{ t: "Every" }, { t: "signal" }, { t: "drifts" }, { t: "in" }, { t: "time" }] },
  { agent: "b", words: [{ t: "Hold" }, { t: "the" }, { t: "quiet" }, { t: "in" }, { t: "your" }, { t: "hands" }] },
  { agent: "a", words: [{ t: "Turn" }, { t: "the" }, { t: "static" }, { t: "into" }, { t: "light" }, { t: "(fade in)", bg: true }] },
  { agent: "b", words: [{ t: "We" }, { t: "don't" }, { t: "need" }, { t: "to" }, { t: "say" }, { t: "goodbye" }] }
];

const state = {
  tab: "home",
  playing: true,
  liked: new Set(["v1", "v3"]),
  queue: [...TRACKS],
  currentIndex: 0,
  lastRemoved: null,
  lyricLine: 1,
  lyricWord: 2,
  progress: 0.34,
  prefs: {
    aurora: true,
    lyricsBlur: true,
    sponsorBlock: true,
    skipSilence: false,
    normalization: true,
    bassBoost: false,
    haptics: true,
    crossfadeSec: 4,
    seekBarStyle: "wavy"
  }
};

function currentTrack() {
  return state.queue[state.currentIndex] || TRACKS[0];
}

function showSnack(text, onUndo) {
  const el = document.getElementById("snackbar");
  document.getElementById("snackText").textContent = text;
  const btn = document.getElementById("snackAction");
  btn.onclick = () => {
    if (onUndo) onUndo();
    el.classList.remove("show");
  };
  el.classList.add("show");
  clearTimeout(window.__snackTimer);
  window.__snackTimer = setTimeout(() => el.classList.remove("show"), 3500);
}

function updateMiniplayer() {
  const t = currentTrack();
  document.getElementById("miniTitle").textContent = t.title;
  document.getElementById("miniArtist").textContent = `${t.artist} • ${t.album}`;
  document.getElementById("miniArt").style.background = t.grad;
  document.getElementById("miniPlay").textContent = state.playing ? "❚❚" : "▶";
  document.getElementById("miniLike").textContent = state.liked.has(t.id) ? "♥" : "♡";
  document.getElementById("miniProgress").style.width = `${Math.round(state.progress * 100)}%`;
}

function renderHome() {
  const moods = ["Quick Picks", "Chill", "Energize", "Focus", "Romance", "Charts"];
  return `
    <div class="chip-row">${moods.map((m, i) => `<button class="chip ${i === 0 ? "active" : ""}">${m}</button>`).join("")}</div>
    <div class="section-title"><span>Speed Dial</span><small>6 pinned</small></div>
    <div class="dial-grid">
      ${TRACKS.map((t, i) => `
        <div class="dial-card" onclick="playIdx(${i})">
          <div class="dial-art" style="background:${t.grad}"></div>
          <div class="dial-title">${t.title}</div>
          <div class="dial-sub">${t.artist}</div>
        </div>
      `).join("")}
    </div>
    <div class="section-title"><span>Quick Picks</span><small>Tap to play • Swipe ready</small></div>
    <div class="track-list">
      ${state.queue.map((t, i) => trackRow(t, i)).join("")}
    </div>
  `;
}

function trackRow(t, i) {
  const active = i === state.currentIndex ? "playing" : "";
  return `
    <div class="track-row ${active}" onclick="playIdx(${i})">
      <div class="track-art" style="background:${t.grad}"></div>
      <div class="track-meta">
        <div class="track-title">${t.title}</div>
        <div class="track-sub">${t.artist} • ${t.album}</div>
      </div>
      <div class="track-dur">${t.dur}</div>
    </div>
  `;
}

function renderSearch() {
  return `
    <div class="search-box">
      <span>⌕</span>
      <input id="searchInput" placeholder="Songs, albums, artists, playlists..." oninput="filterSearch(this.value)" />
    </div>
    <div class="chip-row">
      <button class="chip active">All</button>
      <button class="chip">Songs</button>
      <button class="chip">Albums</button>
      <button class="chip">Artists</button>
      <button class="chip">Playlists</button>
    </div>
    <div class="section-title"><span>Instant Suggestions</span><small>InnerTube + Local</small></div>
    <div class="track-list" id="searchResults">${state.queue.map((t, i) => trackRow(t, i)).join("")}</div>
  `;
}

window.filterSearch = (q) => {
  const norm = q.trim().toLowerCase();
  const list = document.getElementById("searchResults");
  if (!list) return;
  const filtered = state.queue.filter(t => !norm || t.title.toLowerCase().includes(norm) || t.artist.toLowerCase().includes(norm));
  list.innerHTML = filtered.map((t) => trackRow(t, state.queue.indexOf(t))).join("") || `<p class="mono">No matching tracks.</p>`;
};

function renderLibrary() {
  const likedTracks = state.queue.filter(t => state.liked.has(t.id));
  return `
    <div class="chip-row">
      <button class="chip active">Favorites (${likedTracks.length})</button>
      <button class="chip">History</button>
      <button class="chip">Offline Cache</button>
      <button class="chip">Playlists</button>
    </div>
    <div class="setting-card" style="margin-top:12px;">
      <div class="setting-row">
        <div>
          <div class="setting-label">Import CSV Playlist</div>
          <div class="setting-desc">Exportify / TuneMyMusic parsed in Rust</div>
        </div>
        <button class="pill-btn" onclick="runCsvDemo()">Test Import</button>
      </div>
      <div class="setting-row">
        <div>
          <div class="setting-label">Schema Engine</div>
          <div class="setting-desc">14 SQLite tables (schema v32)</div>
        </div>
        <button class="pill-btn" onclick="openStatsSheet()">Inspect</button>
      </div>
    </div>
    <div class="section-title"><span>Liked Songs</span><small>${likedTracks.length} tracks</small></div>
    <div class="track-list">${likedTracks.map((t) => trackRow(t, state.queue.indexOf(t))).join("")}</div>
  `;
}

function renderLyrics() {
  return `
    <div class="section-title"><span>Word-Synced Lyrics</span><small>12 Sources • Tap line to seek</small></div>
    <div class="chip-row">
      <button class="chip active">LRCRed</button>
      <button class="chip">BetterLyrics</button>
      <button class="chip">LyricsPlus</button>
      <button class="chip">SimpMusic</button>
      <button class="chip">LRCLIB</button>
    </div>
    <div class="lyrics-stage">
      ${SAMPLE_LYRICS.map((line, li) => {
        const isActive = li === state.lyricLine;
        const cls = `lyric-line ${line.agent === "b" ? "agent-b" : ""} ${isActive ? "active" : ""} ${!isActive && state.prefs.lyricsBlur ? "blurred" : ""}`;
        const html = line.words.map((w, wi) => {
          const wCls = `${w.bg ? "word-bg" : ""} ${isActive && wi <= state.lyricWord ? "word-active" : ""}`;
          return `<span class="${wCls}">${w.t}</span>`;
        }).join(" ");
        return `<div class="${cls}" onclick="seekLyric(${li})">${html}</div>`;
      }).join("")}
    </div>
  `;
}

function renderSettings() {
  const tog = (key, label, desc) => `
    <div class="setting-row">
      <div><div class="setting-label">${label}</div><div class="setting-desc">${desc}</div></div>
      <button class="toggle ${state.prefs[key] ? "on" : ""}" onclick="togglePref('${key}')"></button>
    </div>`;
  return `
    <div class="setting-card" style="margin-bottom:12px;">
      <div class="setting-row">
        <div>
          <div class="setting-label">Vela 1.0.0</div>
          <div class="setting-desc">Built for ANIR</div>
        </div>
        <span class="mono">arm64</span>
      </div>
    </div>
    <div class="section-title"><span>Audio & Playback</span><small>Rust DSP Engine</small></div>
    <div class="setting-card">
      ${tog("sponsorBlock", "SponsorBlock Auto-Skip", "Skips 9 non-music segment categories")}
      ${tog("skipSilence", "Skip Silence", "RMS silence threshold detector")}
      ${tog("normalization", "Volume Normalization", "dB target gain limiter")}
      ${tog("bassBoost", "Bass Boost", "Native FX preset (0–1000)")}
      <div class="setting-row">
        <div><div class="setting-label">Crossfade Duration</div><div class="setting-desc">Equal-power curve: ${state.prefs.crossfadeSec}s</div></div>
        <button class="pill-btn" onclick="cycleCrossfade()">${state.prefs.crossfadeSec}s</button>
      </div>
    </div>
    <div class="section-title"><span>Lyrics Sources (${LYRICS_SOURCES.length})</span><small>Priority Order</small></div>
    <div class="setting-card">
      ${LYRICS_SOURCES.map((s, idx) => `
        <div class="setting-row">
          <div>
            <div class="setting-label">${idx + 1}. ${s.label}</div>
            <div class="setting-desc">${s.detail} ${s.wordSynced ? "• Word-sync" : "• Line/Plain"}</div>
          </div>
          <span class="mono">${s.id}</span>
        </div>
      `).join("")}
    </div>
  `;
}

function render() {
  const root = document.getElementById("viewRoot");
  if (state.tab === "home") root.innerHTML = renderHome();
  else if (state.tab === "search") root.innerHTML = renderSearch();
  else if (state.tab === "library") root.innerHTML = renderLibrary();
  else if (state.tab === "lyrics") root.innerHTML = renderLyrics();
  else root.innerHTML = renderSettings();
  updateMiniplayer();
}

window.playIdx = (i) => {
  state.currentIndex = i;
  state.playing = true;
  state.progress = 0.08;
  render();
};

window.seekLyric = (i) => {
  state.lyricLine = i;
  state.lyricWord = 99;
  render();
};

window.togglePref = (key) => {
  state.prefs[key] = !state.prefs[key];
  render();
};

window.cycleCrossfade = () => {
  state.prefs.crossfadeSec = (state.prefs.crossfadeSec + 2) % 14;
  bridge.call({ action: "set_crossfade", seconds: state.prefs.crossfadeSec });
  render();
};

window.runCsvDemo = () => {
  const res = bridge.call({ action: "import_csv", csv: "Track Name,Artist Name,Duration (ms)\nSolaris,Vela,210000" });
  showSnack(res && res.ok ? `Rust CSV imported ${res.count} track` : "CSV importer ready (browser preview)");
};

window.openQueueSheet = () => {
  document.getElementById("sheetBody").innerHTML = `
    <div class="section-title" style="margin-top:0;"><span>Glass Queue</span><small>${state.queue.length} tracks</small></div>
    <div class="track-list">
      ${state.queue.map((t, i) => `
        <div class="track-row ${i === state.currentIndex ? "playing" : ""}">
          <div class="track-art" style="background:${t.grad}" onclick="playIdx(${i})"></div>
          <div class="track-meta" onclick="playIdx(${i})">
            <div class="track-title">${t.title}</div>
            <div class="track-sub">${t.artist}</div>
          </div>
          <button class="pill-btn" onclick="removeQueue(${i})">✕</button>
        </div>
      `).join("")}
    </div>`;
  document.getElementById("sheetBackdrop").classList.add("open");
};

window.removeQueue = (i) => {
  const [removed] = state.queue.splice(i, 1);
  state.lastRemoved = { i, removed };
  if (state.currentIndex >= state.queue.length) state.currentIndex = Math.max(0, state.queue.length - 1);
  openQueueSheet();
  render();
  showSnack(`Removed "${removed.title}"`, () => {
    state.queue.splice(state.lastRemoved.i, 0, state.lastRemoved.removed);
    openQueueSheet();
    render();
  });
};

window.openStatsSheet = () => {
  const ping = bridge.call({ action: "ping" }) || { engine: "vela-core-rust (preview)", schemaTables: 14, lyricsSources: 12 };
  document.getElementById("sheetBody").innerHTML = `
    <div class="section-title" style="margin-top:0;"><span>Stats for Nerds</span><small>Engine Telemetry</small></div>
    <div class="setting-card mono">
      engine: ${ping.engine}<br/>
      nativeLoaded: ${bridge.isNative()}<br/>
      schemaTables: ${ping.schemaTables}<br/>
      lyricsSources: ${ping.lyricsSources}<br/>
      crossfadeSec: ${state.prefs.crossfadeSec}<br/>
      sponsorBlock: ${state.prefs.sponsorBlock}
    </div>`;
  document.getElementById("sheetBackdrop").classList.add("open");
};

document.querySelectorAll(".dock-btn").forEach(btn => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".dock-btn").forEach(b => b.classList.remove("active"));
    btn.classList.add("active");
    state.tab = btn.dataset.tab;
    render();
  });
});

document.getElementById("miniPlay").addEventListener("click", () => { state.playing = !state.playing; updateMiniplayer(); });
document.getElementById("miniLike").addEventListener("click", () => {
  const id = currentTrack().id;
  if (state.liked.has(id)) state.liked.delete(id); else state.liked.add(id);
  updateMiniplayer();
});
document.getElementById("btnQueueOpen").addEventListener("click", openQueueSheet);
document.getElementById("btnStats").addEventListener("click", openStatsSheet);
document.getElementById("sheetBackdrop").addEventListener("click", (e) => {
  if (e.target.id === "sheetBackdrop") e.currentTarget.classList.remove("open");
});

const ping = bridge.call({ action: "ping" });
if (ping && ping.ok) {
  document.getElementById("engineBadge").textContent = "RUST LIVE";
}

render();
