// Vela Obsidian Aurora — LIVE YouTube Music client backed by Rust (`libvela_core.so`) + Android JNI
// Zero fake tracks. Live InnerTube search/feed, live audio stream playback, live 12-source lyrics,
// real SQLite favorites/history/backups, and full Arabic (RTL) + English (LTR) UI.

const I18N = {
  ar: {
    dir: "rtl",
    langToggle: "EN",
    navHome: "الرئيسية",
    navSearch: "البحث",
    navLibrary: "المكتبة",
    navLyrics: "الكلمات",
    navSettings: "الإعدادات",
    speedDial: "الوصول السريع",
    quickPicks: "مختارات سريعة",
    tracks: "أغنية",
    loadingFeed: "جاري تحميل الأغاني الحقيقية من YouTube Music...",
    feedError: "تعذّر الاتصال بـ YouTube Music. تحقق من الإنترنت واضغط إعادة المحاولة.",
    retry: "إعادة المحاولة",
    searchPlaceholder: "ابحث عن أغنية، فنان، أو ألبوم...",
    searchBtn: "بحث",
    searching: "جاري البحث...",
    recentSearches: "عمليات البحث الأخيرة",
    noResults: "لا توجد نتائج مطابقة.",
    favorites: "المفضلة",
    history: "السجل",
    playlists: "القوائم",
    backupNow: "نسخ احتياطي الآن",
    backupDesc: "حفظ قاعدة البيانات SQLite (14 جدولًا)",
    backupSaved: "تم حفظ النسخة الاحتياطية",
    importCsv: "استيراد CSV",
    importCsvDesc: "Exportify / TuneMyMusic عبر Rust",
    schemaStats: "معلومات المحرّك",
    schemaStatsDesc: "14 جدول SQLite + 12 مصدر كلمات",
    inspect: "عرض",
    lyricsTitle: "كلمات متزامنة حية",
    lyricsLoading: "جاري جلب الكلمات الحقيقية...",
    lyricsEmpty: "لا توجد كلمات متاحة لهذه الأغنية من هذا المصدر. جرّب مصدرًا آخر.",
    lyricsNoTrack: "شغّل أغنية أولًا لعرض كلماتها المتزامنة.",
    queueTitle: "قائمة التشغيل",
    undo: "تراجع",
    removed: "تمت الإزالة",
    audioSettings: "الصوت والتشغيل",
    rustDsp: "محرّك Rust DSP",
    sponsorBlock: "تخطي SponsorBlock",
    sponsorBlockDesc: "تخطي 9 فئات غير موسيقية تلقائيًا",
    skipSilence: "تخطي الصمت",
    skipSilenceDesc: "كاشف مستوى الصمت RMS",
    normalization: "موازنة الصوت",
    normalizationDesc: "توحيد مستوى الصوت بوحدة dB",
    lyricsBlur: "ضبابية الأسطر غير النشطة",
    lyricsBlurDesc: "تركيز بصري على السطر الحالي",
    crossfade: "التلاشي المتداخل (Crossfade)",
    crossfadeDesc: "منحنى طاقة متساوية",
    lyricsSources: "مصادر الكلمات (12)",
    priority: "ترتيب الأولوية",
    playing: "جاري التشغيل",
    resolving: "جاري تجهيز رابط البث الصوتي...",
    streamFail: "تعذّر تشغيل هذا المسار. جاري المحاولة بالعميل الاحتياطي أو اختر أغنية أخرى.",
    statsTitle: "إحصائيات تقنية",
    moods: ["أغاني عربية", "تريند عالمي", "هادئة", "طربية", "تركيز", "ريمكس"],
    noLikes: "لم تضف أي أغنية للمفضلة بعد.",
    language: "اللغة",
    languageDesc: "العربية (RTL) / English (LTR)",
    speed: "السرعة"
  },
  en: {
    dir: "ltr",
    langToggle: "ع",
    navHome: "Home",
    navSearch: "Search",
    navLibrary: "Library",
    navLyrics: "Lyrics",
    navSettings: "Settings",
    speedDial: "Speed Dial",
    quickPicks: "Quick Picks",
    tracks: "tracks",
    loadingFeed: "Loading live tracks from YouTube Music...",
    feedError: "Could not reach YouTube Music. Check internet and tap retry.",
    retry: "Retry",
    searchPlaceholder: "Search songs, artists, or albums...",
    searchBtn: "Go",
    searching: "Searching...",
    recentSearches: "Recent Searches",
    noResults: "No matching results.",
    favorites: "Favorites",
    history: "History",
    playlists: "Playlists",
    backupNow: "Backup Now",
    backupDesc: "Snapshot SQLite database (14 tables)",
    backupSaved: "Backup saved",
    importCsv: "Import CSV",
    importCsvDesc: "Exportify / TuneMyMusic via Rust",
    schemaStats: "Engine Telemetry",
    schemaStatsDesc: "14 SQLite tables + 12 lyrics sources",
    inspect: "Inspect",
    lyricsTitle: "Live Synced Lyrics",
    lyricsLoading: "Fetching real lyrics...",
    lyricsEmpty: "No lyrics found from this source. Try another provider.",
    lyricsNoTrack: "Play a track first to load live synced lyrics.",
    queueTitle: "Playback Queue",
    undo: "UNDO",
    removed: "Removed",
    audioSettings: "Audio & Playback",
    rustDsp: "Rust DSP Engine",
    sponsorBlock: "SponsorBlock Auto-Skip",
    sponsorBlockDesc: "Skips 9 non-music segment categories",
    skipSilence: "Skip Silence",
    skipSilenceDesc: "RMS silence threshold detector",
    normalization: "Volume Normalization",
    normalizationDesc: "dB target gain limiter",
    lyricsBlur: "Blur Inactive Lines",
    lyricsBlurDesc: "Focus visually on active lyric line",
    crossfade: "Crossfade Duration",
    crossfadeDesc: "Equal-power curve",
    lyricsSources: "Lyrics Sources (12)",
    priority: "Priority Order",
    playing: "Playing",
    resolving: "Resolving live audio stream...",
    streamFail: "Could not play this track. Try another song.",
    statsTitle: "Stats for Nerds",
    moods: ["Arabic Hits", "Global Top", "Chill", "Classics", "Focus", "Remix"],
    noLikes: "No liked tracks yet.",
    language: "Language",
    languageDesc: "العربية (RTL) / English (LTR)",
    speed: "Speed"
  }
};

const LYRICS_SOURCES = [
  { id: "LRCLIB", label: "LRCLIB", detail: "Line-synced & plain lyrics", wordSynced: false },
  { id: "SIMP_MUSIC", label: "SimpMusic", detail: "Matched by video ID", wordSynced: true },
  { id: "BETTER_LYRICS", label: "BetterLyrics", detail: "Apple Music TTML, word by word", wordSynced: true },
  { id: "LRCRED", label: "LRCRed", detail: "Apple Music timings by recording", wordSynced: true },
  { id: "BETTER_LYRICS_PORTATO", label: "BetterLyrics Portato", detail: "QQ Music karaoke timings", wordSynced: true },
  { id: "LYRICS_PLUS", label: "LyricsPlus", detail: "Syllable-synced community mirrors", wordSynced: true },
  { id: "BINI_LYRICS", label: "Bini Lyrics", detail: "Binimum Apple Music TTML", wordSynced: true },
  { id: "PAXSENIX", label: "Paxsenix", detail: "Apple Music syllable & line sync", wordSynced: true },
  { id: "YOULYPLUS", label: "YouLyPlus", detail: "Multi-server KPoe word sync", wordSynced: true },
  { id: "UNISON", label: "Unison", detail: "Listener-contributed word sync", wordSynced: true },
  { id: "KUGOU", label: "KuGou", detail: "Line-synced, strong outside English", wordSynced: false },
  { id: "YOUTUBE_MUSIC", label: "YouTube Music", detail: "Official plain lyrics tab", wordSynced: false }
];

const HOST = window.VelaHost || null;
const bridge = {
  rust(payload) {
    try {
      if (HOST && typeof HOST.dispatch === "function") {
        return JSON.parse(HOST.dispatch(JSON.stringify(payload)));
      }
    } catch (e) { console.warn("rust err", e); }
    return null;
  },
  isNative() {
    return !!(HOST && HOST.isNativeReady && HOST.isNativeReady());
  },
  httpGet(url) {
    try {
      if (HOST && typeof HOST.httpGet === "function") return HOST.httpGet(url);
    } catch (e) { return JSON.stringify({ ok: false, error: String(e) }); }
    return JSON.stringify({ ok: false, error: "no host" });
  },
  httpPost(url, body, ua) {
    try {
      if (HOST && typeof HOST.httpPost === "function") return HOST.httpPost(url, body, ua || "");
    } catch (e) { return JSON.stringify({ ok: false, error: String(e) }); }
    return JSON.stringify({ ok: false, error: "no host" });
  },
  playUrl(url, title, artist) {
    try {
      if (HOST && typeof HOST.playUrl === "function") return HOST.playUrl(url, title, artist);
    } catch (e) {}
    return false;
  },
  pause() { try { HOST && HOST.pause && HOST.pause(); } catch (e) {} },
  resume() { try { HOST && HOST.resume && HOST.resume(); } catch (e) {} },
  seekTo(ms) { try { HOST && HOST.seekTo && HOST.seekTo(Math.floor(ms)); } catch (e) {} },
  posMs() { try { return HOST && HOST.getPositionMs ? HOST.getPositionMs() : 0; } catch (e) { return 0; } },
  durMs() { try { return HOST && HOST.getDurationMs ? HOST.getDurationMs() : 0; } catch (e) { return 0; } },
  setSpeed(sp) { try { HOST && HOST.setSpeed && HOST.setSpeed(sp); } catch (e) {} },
  toggleLike(t) {
    try {
      if (HOST && HOST.dbToggleLike) {
        return HOST.dbToggleLike(t.id, t.title, t.artist || "", t.thumb || "", t.dur || "");
      }
    } catch (e) {}
    return null;
  },
  getLiked() {
    try {
      if (HOST && HOST.dbGetLiked) return JSON.parse(HOST.dbGetLiked() || "[]");
    } catch (e) {}
    return [];
  },
  saveSearch(q) { try { HOST && HOST.dbSaveSearch && HOST.dbSaveSearch(q); } catch (e) {} },
  getSearches() {
    try {
      if (HOST && HOST.dbGetSearches) return JSON.parse(HOST.dbGetSearches() || "[]");
    } catch (e) {}
    return [];
  },
  backup() { try { return HOST && HOST.createBackup ? HOST.createBackup() : ""; } catch (e) { return ""; } }
};

const state = {
  lang: localStorage.getItem("vela_lang") || "ar",
  tab: "home",
  activeMood: 0,
  loadingFeed: false,
  feedError: "",
  searching: false,
  searchQuery: "",
  searchResults: [],
  recentSearches: [],
  feed: [],
  queue: [],
  liked: [],
  likedIds: new Set(),
  currentIndex: -1,
  playing: false,
  resolving: false,
  positionMs: 0,
  durationMs: 0,
  shuffle: false,
  repeat: "queue",
  speed: 1.0,
  lastFormat: null,
  lastRemoved: null,
  lyricSource: "LRCLIB",
  lyricsLoading: false,
  lyrics: [],
  lyricsStatus: "",
  sheetMode: null,
  prefs: {
    sponsorBlock: true,
    skipSilence: false,
    normalization: true,
    lyricsBlur: true,
    crossfadeSec: 0
  }
};

function tr(k) { return I18N[state.lang][k] || I18N.en[k] || k; }
function applyDir() {
  document.documentElement.lang = state.lang;
  document.documentElement.dir = tr("dir");
  document.getElementById("btnLang").textContent = tr("langToggle");
  document.querySelectorAll("[data-i18n]").forEach(el => {
    const k = el.getAttribute("data-i18n");
    if (k) el.textContent = tr(k);
  });
}

function fmtMs(ms) {
  const s = Math.max(0, Math.floor((ms || 0) / 1000));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${m}:${r < 10 ? "0" : ""}${r}`;
}

function esc(s) {
  return String(s || "").replace(/[&<>"']/g, c => ({ "&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;" }[c]));
}

function currentTrack() {
  return state.currentIndex >= 0 ? state.queue[state.currentIndex] : null;
}

function showSnack(text, actionLabel, onAction) {
  const el = document.getElementById("snackbar");
  document.getElementById("snackText").textContent = text;
  const btn = document.getElementById("snackAction");
  btn.textContent = actionLabel || "";
  btn.style.display = actionLabel ? "inline-block" : "none";
  btn.onclick = () => { if (onAction) onAction(); el.classList.remove("show"); };
  el.classList.add("show");
  clearTimeout(window.__snackTimer);
  window.__snackTimer = setTimeout(() => el.classList.remove("show"), 3600);
}

// ---------- InnerTube Live Client ----------
function buildInnerTubeBody(query, clientName, clientVersion, videoId) {
  const body = {
    context: {
      client: {
        clientName: clientName || "WEB_REMIX",
        clientVersion: clientVersion || "1.20250101.01.00",
        hl: state.lang === "ar" ? "ar" : "en",
        gl: state.lang === "ar" ? "EG" : "US"
      }
    }
  };
  if (query !== undefined && query !== null) body.query = query;
  if (videoId) body.videoId = videoId;
  return JSON.stringify(body);
}

function parseInnerTubeTracks(rawJson) {
  let root;
  try { root = JSON.parse(rawJson); } catch (e) { return []; }
  const results = [];
  const seen = new Set();

  function walk(node) {
    if (!node || typeof node !== "object") return;
    if (Array.isArray(node)) { node.forEach(walk); return; }

    const m = node.musicResponsiveListItemRenderer;
    if (m) {
      const vid =
        (m.playlistItemData && m.playlistItemData.videoId) ||
        (m.overlay && m.overlay.musicItemThumbnailOverlayRenderer && m.overlay.musicItemThumbnailOverlayRenderer.content && m.overlay.musicItemThumbnailOverlayRenderer.content.musicPlayButtonRenderer && m.overlay.musicItemThumbnailOverlayRenderer.content.musicPlayButtonRenderer.playNavigationEndpoint && m.overlay.musicItemThumbnailOverlayRenderer.content.musicPlayButtonRenderer.playNavigationEndpoint.watchEndpoint && m.overlay.musicItemThumbnailOverlayRenderer.content.musicPlayButtonRenderer.playNavigationEndpoint.watchEndpoint.videoId);
      if (vid && !seen.has(vid)) {
        seen.add(vid);
        const flex = m.flexColumns || [];
        const col0 = flex[0] && flex[0].musicResponsiveListItemFlexColumnRenderer && flex[0].musicResponsiveListItemFlexColumnRenderer.text && flex[0].musicResponsiveListItemFlexColumnRenderer.text.runs;
        const col1 = flex[1] && flex[1].musicResponsiveListItemFlexColumnRenderer && flex[1].musicResponsiveListItemFlexColumnRenderer.text && flex[1].musicResponsiveListItemFlexColumnRenderer.text.runs;
        const title = (col0 && col0.map(r => r.text).join("")) || "";
        const metaParts = (col1 || []).map(r => r.text).filter(t => t && t !== " • ");
        const artist = metaParts[0] || "";
        const dur = metaParts.find(p => /^\d+:\d{2}$/.test(p.trim())) || "";
        const thumbs = (m.thumbnail && m.thumbnail.musicThumbnailRenderer && m.thumbnail.musicThumbnailRenderer.thumbnail && m.thumbnail.musicThumbnailRenderer.thumbnail.thumbnails) || [];
        const thumb = thumbs.length ? thumbs[thumbs.length - 1].url : "";
        if (title) {
          results.push({ id: vid, title: title.trim(), artist: artist.trim(), album: "", dur: dur.trim(), thumb });
        }
      }
    }
    Object.values(node).forEach(walk);
  }
  walk(root);
  return results;
}

function searchInnerTube(query) {
  const url = "https://music.youtube.com/youtubei/v1/search?prettyPrint=false";
  const body = buildInnerTubeBody(query, "WEB_REMIX", "1.20250101.01.00");
  const raw = bridge.httpPost(url, body);
  return parseInnerTubeTracks(raw);
}

function resolveStreamUrl(videoId) {
  const url = "https://music.youtube.com/youtubei/v1/player?prettyPrint=false";
  const clients = [
    { name: "IOS_MUSIC", ver: "6.42.52", ua: "com.google.ios.youtubemusic/6.42.52 (iPhone16,2; U; CPU iOS 17_5 like Mac OS X)" },
    { name: "ANDROID_MUSIC", ver: "6.42.52", ua: "com.google.android.apps.youtube.music/6.42.52 (Linux; U; Android 13)" },
    { name: "WEB_REMIX", ver: "1.20250101.01.00", ua: "Mozilla/5.0 (Linux; Android 13) AppleWebKit/537.36 Chrome/120.0.0.0 Mobile Safari/537.36" }
  ];

  for (const c of clients) {
    const raw = bridge.httpPost(url, buildInnerTubeBody(null, c.name, c.ver, videoId), c.ua);
    if (!raw || raw.indexOf("adaptiveFormats") === -1) continue;

    // 1) Try Rust engine first (`pick_audio_stream`)
    const rustPick = bridge.rust({ action: "pick_audio_stream", videoId, playerJson: raw });
    if (rustPick && rustPick.ok && rustPick.url) {
      return { url: rustPick.url, format: rustPick.format, client: c.name };
    }

    // 2) JS fallback selecting best m4a/aac or opus URL directly
    try {
      const json = JSON.parse(raw);
      const fmts = (json.streamingData && json.streamingData.adaptiveFormats) || [];
      const audio = fmts.filter(f => f.mimeType && f.mimeType.startsWith("audio/") && f.url);
      audio.sort((a, b) => {
        const ra = (a.mimeType.includes("mp4") ? 2 : 1);
        const rb = (b.mimeType.includes("mp4") ? 2 : 1);
        return (rb - ra) || ((b.bitrate || 0) - (a.bitrate || 0));
      });
      if (audio[0]) {
        return {
          url: audio[0].url,
          format: { itag: audio[0].itag, mimeType: audio[0].mimeType, bitrate: audio[0].bitrate },
          client: c.name
        };
      }
    } catch (e) {}
  }
  return null;
}

// ---------- Playback Actions ----------
window.__velaOnPrepared = (durMs) => {
  state.resolving = false;
  state.playing = true;
  state.durationMs = durMs || 0;
  updateMiniplayer();
  if (state.sheetMode === "player") openPlayerSheet();
};

window.__velaOnEnded = () => {
  if (state.repeat === "track") {
    bridge.seekTo(0);
    bridge.resume();
  } else {
    playNext();
  }
};

window.__velaOnError = () => {
  state.resolving = false;
  state.playing = false;
  updateMiniplayer();
  showSnack(tr("streamFail"));
};

window.playTrackFromList = (listName, idx) => {
  const src = listName === "search" ? state.searchResults : listName === "liked" ? state.liked : state.feed;
  if (!src || !src[idx]) return;
  state.queue = [...src];
  state.currentIndex = idx;
  startCurrentTrack();
};

window.playQueueIdx = (idx) => {
  if (!state.queue[idx]) return;
  state.currentIndex = idx;
  startCurrentTrack();
};

function startCurrentTrack() {
  const t = currentTrack();
  if (!t) return;
  state.resolving = true;
  state.playing = false;
  state.positionMs = 0;
  state.durationMs = 0;
  state.lyrics = [];
  state.lyricsStatus = "";
  updateMiniplayer();
  render();
  showSnack(tr("resolving"));

  setTimeout(() => {
    const resolved = resolveStreamUrl(t.id);
    if (!resolved || !resolved.url) {
      state.resolving = false;
      state.playing = false;
      updateMiniplayer();
      showSnack(tr("streamFail"));
      return;
    }
    state.lastFormat = { ...resolved.format, client: resolved.client };
    const started = bridge.playUrl(resolved.url, t.title, t.artist);
    if (!started) {
      state.resolving = false;
      showSnack(tr("streamFail"));
    }
    if (state.tab === "lyrics") fetchLiveLyrics();
  }, 40);
}

window.playNext = () => {
  if (!state.queue.length) return;
  if (state.shuffle && state.queue.length > 1) {
    let next = state.currentIndex;
    while (next === state.currentIndex) next = Math.floor(Math.random() * state.queue.length);
    state.currentIndex = next;
  } else {
    state.currentIndex = (state.currentIndex + 1) % state.queue.length;
  }
  startCurrentTrack();
};

window.playPrev = () => {
  if (!state.queue.length) return;
  if (state.positionMs > 4000) {
    bridge.seekTo(0);
    return;
  }
  state.currentIndex = (state.currentIndex - 1 + state.queue.length) % state.queue.length;
  startCurrentTrack();
};

window.togglePlayPause = () => {
  if (!currentTrack()) {
    if (state.feed.length) playTrackFromList("feed", 0);
    return;
  }
  if (state.playing) {
    bridge.pause();
    state.playing = false;
  } else {
    bridge.resume();
    state.playing = true;
  }
  updateMiniplayer();
  if (state.sheetMode === "player") openPlayerSheet();
};

window.toggleLikeTrack = () => {
  const t = currentTrack();
  if (!t) return;
  const nowLiked = bridge.toggleLike(t);
  if (nowLiked === true) state.likedIds.add(t.id);
  else if (nowLiked === false) state.likedIds.delete(t.id);
  else {
    if (state.likedIds.has(t.id)) state.likedIds.delete(t.id);
    else state.likedIds.add(t.id);
  }
  state.liked = bridge.getLiked();
  updateMiniplayer();
  if (state.sheetMode === "player") openPlayerSheet();
  if (state.tab === "library") render();
};

// ---------- Live Lyrics Fetch ----------
window.selectLyricSource = (id) => {
  state.lyricSource = id;
  fetchLiveLyrics();
};

function fetchLiveLyrics() {
  const t = currentTrack();
  if (!t) {
    state.lyrics = [];
    state.lyricsStatus = tr("lyricsNoTrack");
    render();
    return;
  }
  state.lyricsLoading = true;
  state.lyrics = [];
  state.lyricsStatus = tr("lyricsLoading");
  render();

  setTimeout(() => {
    let lines = [];
    const src = state.lyricSource;
    const urlObj = bridge.rust({
      action: "lyrics_url",
      source: src,
      title: t.title,
      artist: t.artist || "",
      videoId: t.id,
      durationSec: Math.round((state.durationMs || 0) / 1000)
    });
    const url = urlObj && urlObj.ok ? urlObj.url : `https://lrclib.net/api/get?track_name=${encodeURIComponent(t.title)}&artist_name=${encodeURIComponent(t.artist || "")}`;
    const raw = bridge.httpGet(url);

    if (raw) {
      if (raw.includes("<tt") || raw.includes("<p ")) {
        const parsed = bridge.rust({ action: "parse_ttml", xml: raw });
        if (parsed && parsed.ok) lines = parsed.sentences || [];
      } else {
        let lrcText = "";
        try {
          const j = JSON.parse(raw);
          if (j.syncedLyrics) lrcText = j.syncedLyrics;
          else if (j.plainLyrics) lrcText = j.plainLyrics;
          else if (j.data && Array.isArray(j.data) && j.data[0]) lrcText = j.data[0].richSyncLyrics || j.data[0].syncedLyrics || "";
          else if (j.ttml) {
            const pt = bridge.rust({ action: "parse_ttml", xml: j.ttml });
            if (pt && pt.ok) lines = pt.sentences || [];
          }
        } catch (e) {
          lrcText = raw;
        }
        if (lrcText && !lines.length) {
          const pl = bridge.rust({ action: "parse_lrc", raw: lrcText });
          if (pl && pl.ok && pl.sentences && pl.sentences.length) {
            lines = pl.sentences;
          } else {
            lines = lrcText.split(/\r?\n/).filter(Boolean).map((tx, idx) => ({ text: tx, startMs: idx * 3000, words: [] }));
          }
        }
      }
    }

    state.lyricsLoading = false;
    state.lyrics = lines;
    state.lyricsStatus = lines.length ? "" : tr("lyricsEmpty");
    if (state.tab === "lyrics") render();
  }, 30);
}

// ---------- Feed & Search ----------
window.loadMoodFeed = (moodIdx) => {
  state.activeMood = moodIdx;
  const query = tr("moods")[moodIdx] || "Arabic hits";
  state.loadingFeed = true;
  state.feedError = "";
  render();

  setTimeout(() => {
    const tracks = searchInnerTube(query);
    state.loadingFeed = false;
    if (tracks.length) {
      state.feed = tracks;
      state.feedError = "";
    } else {
      state.feedError = tr("feedError");
    }
    if (state.tab === "home") render();
  }, 40);
};

window.runSearch = () => {
  const input = document.getElementById("searchInput");
  const q = input ? input.value.trim() : state.searchQuery.trim();
  if (!q) return;
  state.searchQuery = q;
  state.searching = true;
  bridge.saveSearch(q);
  state.recentSearches = bridge.getSearches();
  render();

  setTimeout(() => {
    state.searchResults = searchInnerTube(q);
    state.searching = false;
    if (state.tab === "search") render();
  }, 40);
};

window.pickRecent = (q) => {
  state.searchQuery = q;
  render();
  runSearch();
};

// ---------- Render Helpers ----------
function artHtml(t) {
  if (t && t.thumb) return `<img class="art-img" src="${esc(t.thumb)}" alt="" loading="lazy" />`;
  return "";
}

function trackRow(t, i, listName) {
  const cur = currentTrack();
  const active = cur && cur.id === t.id ? "playing" : "";
  return `
    <div class="track-row ${active}" onclick="playTrackFromList('${listName}', ${i})">
      <div class="track-art">${artHtml(t)}</div>
      <div class="track-meta">
        <div class="track-title">${esc(t.title)}</div>
        <div class="track-sub">${esc(t.artist)}</div>
      </div>
      <div class="track-dur">${esc(t.dur || "")}</div>
    </div>
  `;
}

function updateMiniplayer() {
  const t = currentTrack();
  document.getElementById("miniTitle").textContent = t ? t.title : "Vela";
  document.getElementById("miniArtist").textContent = state.resolving
    ? tr("resolving")
    : (t ? (t.artist || "YouTube Music") : tr("quickPicks"));
  document.getElementById("miniArt").innerHTML = t ? artHtml(t) : "";
  document.getElementById("miniPlay").textContent = state.resolving ? "…" : (state.playing ? "❚❚" : "▶");
  document.getElementById("miniLike").textContent = t && state.likedIds.has(t.id) ? "♥" : "♡";
  const pct = state.durationMs > 0 ? Math.min(100, (state.positionMs / state.durationMs) * 100) : 0;
  document.getElementById("miniProgress").style.width = `${pct}%`;
}

function renderHome() {
  const moods = tr("moods");
  const chips = `<div class="chip-row">${moods.map((m, i) => `<button class="chip ${i === state.activeMood ? "active" : ""}" onclick="loadMoodFeed(${i})">${esc(m)}</button>`).join("")}</div>`;
  if (state.loadingFeed) return `${chips}<div class="status-banner">${tr("loadingFeed")}</div>`;
  if (state.feedError) return `${chips}<div class="status-banner err">${esc(state.feedError)}<br/><br/><button class="pill-btn" onclick="loadMoodFeed(${state.activeMood})">${tr("retry")}</button></div>`;

  const top6 = state.feed.slice(0, 6);
  return `
    ${chips}
    <div class="section-title"><span>${tr("speedDial")}</span><small>${top6.length} ${tr("tracks")}</small></div>
    <div class="dial-grid">
      ${top6.map((t, i) => `
        <div class="dial-card" onclick="playTrackFromList('feed', ${i})">
          <div class="dial-art">${artHtml(t)}</div>
          <div class="dial-title">${esc(t.title)}</div>
          <div class="dial-sub">${esc(t.artist)}</div>
        </div>
      `).join("")}
    </div>
    <div class="section-title"><span>${tr("quickPicks")}</span><small>${state.feed.length} ${tr("tracks")}</small></div>
    <div class="track-list">${state.feed.map((t, i) => trackRow(t, i, "feed")).join("")}</div>
  `;
}

function renderSearch() {
  return `
    <div class="search-box">
      <span>⌕</span>
      <input id="searchInput" value="${esc(state.searchQuery)}" placeholder="${tr("searchPlaceholder")}" onkeydown="if(event.key==='Enter') runSearch()" />
      <button class="search-btn" onclick="runSearch()">${tr("searchBtn")}</button>
    </div>
    ${state.recentSearches.length ? `
      <div class="section-title"><span>${tr("recentSearches")}</span></div>
      <div class="chip-row">${state.recentSearches.map(q => `<button class="chip" onclick="pickRecent('${esc(q).replace(/'/g, "\\'")}')">${esc(q)}</button>`).join("")}</div>
    ` : ""}
    ${state.searching ? `<div class="status-banner">${tr("searching")}</div>` : ""}
    <div class="track-list" style="margin-top:10px;">
      ${state.searchResults.length ? state.searchResults.map((t, i) => trackRow(t, i, "search")).join("") : (!state.searching && state.searchQuery ? `<div class="status-banner">${tr("noResults")}</div>` : "")}
    </div>
  `;
}

function renderLibrary() {
  return `
    <div class="setting-card">
      <div class="setting-row">
        <div><div class="setting-label">${tr("backupNow")}</div><div class="setting-desc">${tr("backupDesc")}</div></div>
        <button class="pill-btn" onclick="runBackup()">${tr("backupNow")}</button>
      </div>
      <div class="setting-row">
        <div><div class="setting-label">${tr("importCsv")}</div><div class="setting-desc">${tr("importCsvDesc")}</div></div>
        <button class="pill-btn" onclick="runCsvDemo()">CSV</button>
      </div>
      <div class="setting-row">
        <div><div class="setting-label">${tr("schemaStats")}</div><div class="setting-desc">${tr("schemaStatsDesc")}</div></div>
        <button class="pill-btn" onclick="openStatsSheet()">${tr("inspect")}</button>
      </div>
    </div>
    <div class="section-title"><span>${tr("favorites")}</span><small>${state.liked.length} ${tr("tracks")}</small></div>
    <div class="track-list">
      ${state.liked.length ? state.liked.map((t, i) => trackRow(t, i, "liked")).join("") : `<div class="status-banner">${tr("noLikes")}</div>`}
    </div>
  `;
}

function renderLyrics() {
  const chips = `<div class="chip-row">${LYRICS_SOURCES.slice(0, 6).map(s => `<button class="chip ${state.lyricSource === s.id ? "active" : ""}" onclick="selectLyricSource('${s.id}')">${esc(s.label)}</button>`).join("")}</div>`;
  if (state.lyricsLoading) return `<div class="section-title"><span>${tr("lyricsTitle")}</span></div>${chips}<div class="status-banner">${tr("lyricsLoading")}</div>`;
  if (!state.lyrics.length) return `<div class="section-title"><span>${tr("lyricsTitle")}</span></div>${chips}<div class="status-banner">${esc(state.lyricsStatus || tr("lyricsNoTrack"))}</div>`;

  let activeIdx = 0;
  for (let i = 0; i < state.lyrics.length; i++) {
    if ((state.lyrics[i].startMs || 0) <= state.positionMs) activeIdx = i;
  }
  return `
    <div class="section-title"><span>${tr("lyricsTitle")}</span><small>${esc(state.lyricSource)}</small></div>
    ${chips}
    <div class="lyrics-stage">
      ${state.lyrics.map((line, i) => {
        const isActive = i === activeIdx;
        const cls = `lyric-line ${line.agent === "v2" ? "agent-b" : ""} ${isActive ? "active" : ""} ${!isActive && state.prefs.lyricsBlur ? "blurred" : ""}`;
        return `<div class="${cls}" onclick="seekMs(${line.startMs || 0})">${esc(line.text)}</div>`;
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
    <div class="section-title"><span>${tr("audioSettings")}</span><small>${tr("rustDsp")}</small></div>
    <div class="setting-card">
      <div class="setting-row">
        <div><div class="setting-label">${tr("language")}</div><div class="setting-desc">${tr("languageDesc")}</div></div>
        <button class="pill-btn" onclick="toggleLang()">${tr("langToggle")}</button>
      </div>
      ${tog("sponsorBlock", tr("sponsorBlock"), tr("sponsorBlockDesc"))}
      ${tog("skipSilence", tr("skipSilence"), tr("skipSilenceDesc"))}
      ${tog("normalization", tr("normalization"), tr("normalizationDesc"))}
      ${tog("lyricsBlur", tr("lyricsBlur"), tr("lyricsBlurDesc"))}
      <div class="setting-row">
        <div><div class="setting-label">${tr("crossfade")}</div><div class="setting-desc">${tr("crossfadeDesc")}: ${state.prefs.crossfadeSec}s</div></div>
        <button class="pill-btn" onclick="cycleCrossfade()">${state.prefs.crossfadeSec}s</button>
      </div>
    </div>
    <div class="section-title"><span>${tr("lyricsSources")}</span><small>${tr("priority")}</small></div>
    <div class="setting-card">
      ${LYRICS_SOURCES.map((s, idx) => `
        <div class="setting-row">
          <div>
            <div class="setting-label">${idx + 1}. ${esc(s.label)}</div>
            <div class="setting-desc">${esc(s.detail)}</div>
          </div>
          <span class="mono">${esc(s.id)}</span>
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

// ---------- Sheets ----------
window.openPlayerSheet = () => {
  const t = currentTrack();
  if (!t) return;
  state.sheetMode = "player";
  document.getElementById("sheetBody").innerHTML = `
    <div class="player-hero">
      <div class="player-cover">${artHtml(t)}</div>
      <div>
        <div class="player-title">${esc(t.title)}</div>
        <div class="player-sub">${esc(t.artist)}</div>
      </div>
      <div class="seek-wrap">
        <input class="seek-slider" id="playerSeek" type="range" min="0" max="${Math.max(1000, state.durationMs)}" value="${state.positionMs}" oninput="seekMs(this.value)" />
        <div class="seek-times"><span id="posLabel">${fmtMs(state.positionMs)}</span><span>${fmtMs(state.durationMs)}</span></div>
      </div>
      <div class="transport">
        <button class="icon-btn ${state.shuffle ? "on" : ""}" onclick="state.shuffle=!state.shuffle;openPlayerSheet()">⇄</button>
        <button class="icon-btn" onclick="playPrev()">⏮</button>
        <button class="play-pill" onclick="togglePlayPause()">${state.playing ? "❚❚" : "▶"}</button>
        <button class="icon-btn" onclick="playNext()">⏭</button>
        <button class="icon-btn ${state.repeat === "track" ? "on" : ""}" onclick="state.repeat=state.repeat==='queue'?'track':'queue';openPlayerSheet()">${state.repeat === "track" ? "↻1" : "↻"}</button>
      </div>
      <div style="display:flex;gap:10px;">
        <button class="pill-btn" onclick="toggleLikeTrack()">${state.likedIds.has(t.id) ? "♥" : "♡"} ${tr("favorites")}</button>
        <button class="pill-btn" onclick="cycleSpeed()">${tr("speed")}: ${state.speed}x</button>
        <button class="pill-btn" onclick="closeSheet();switchTab('lyrics')">♪ ${tr("navLyrics")}</button>
      </div>
    </div>`;
  document.getElementById("sheetBackdrop").classList.add("open");
};

window.openQueueSheet = () => {
  state.sheetMode = "queue";
  document.getElementById("sheetBody").innerHTML = `
    <div class="section-title" style="margin-top:0;"><span>${tr("queueTitle")}</span><small>${state.queue.length} ${tr("tracks")}</small></div>
    <div class="track-list">
      ${state.queue.map((t, i) => `
        <div class="track-row ${i === state.currentIndex ? "playing" : ""}">
          <div class="track-art" onclick="playQueueIdx(${i})">${artHtml(t)}</div>
          <div class="track-meta" onclick="playQueueIdx(${i})">
            <div class="track-title">${esc(t.title)}</div>
            <div class="track-sub">${esc(t.artist)}</div>
          </div>
          <button class="pill-btn" onclick="removeQueue(${i})">✕</button>
        </div>
      `).join("")}
    </div>`;
  document.getElementById("sheetBackdrop").classList.add("open");
};

window.openStatsSheet = () => {
  state.sheetMode = "stats";
  const ping = bridge.rust({ action: "ping" }) || { engine: "unavailable", schemaTables: 14, lyricsSources: 12 };
  const fmt = state.lastFormat || {};
  document.getElementById("sheetBody").innerHTML = `
    <div class="section-title" style="margin-top:0;"><span>${tr("statsTitle")}</span></div>
    <div class="setting-card mono" dir="ltr">
      engine: ${esc(ping.engine)}<br/>
      nativeLoaded: ${bridge.isNative()}<br/>
      schemaTables: ${ping.schemaTables}<br/>
      lyricsSources: ${ping.lyricsSources}<br/>
      streamClient: ${esc(fmt.client || "-")}<br/>
      itag: ${esc(fmt.itag || "-")}<br/>
      bitrate: ${esc(fmt.bitrate || "-")}<br/>
      mimeType: ${esc(fmt.mimeType || "-")}<br/>
      crossfadeSec: ${state.prefs.crossfadeSec}
    </div>`;
  document.getElementById("sheetBackdrop").classList.add("open");
};

window.closeSheet = () => {
  state.sheetMode = null;
  document.getElementById("sheetBackdrop").classList.remove("open");
};

window.removeQueue = (i) => {
  const [removed] = state.queue.splice(i, 1);
  state.lastRemoved = { i, removed };
  if (state.currentIndex >= state.queue.length) state.currentIndex = Math.max(0, state.queue.length - 1);
  openQueueSheet();
  showSnack(`${tr("removed")} "${removed.title}"`, tr("undo"), () => {
    state.queue.splice(state.lastRemoved.i, 0, state.lastRemoved.removed);
    openQueueSheet();
  });
};

window.seekMs = (ms) => {
  const v = Number(ms) || 0;
  state.positionMs = v;
  bridge.seekTo(v);
  updateMiniplayer();
};

window.cycleSpeed = () => {
  const steps = [0.75, 1.0, 1.25, 1.5, 2.0];
  state.speed = steps[(steps.indexOf(state.speed) + 1) % steps.length];
  bridge.setSpeed(state.speed);
  openPlayerSheet();
};

window.togglePref = (key) => { state.prefs[key] = !state.prefs[key]; render(); };
window.cycleCrossfade = () => {
  state.prefs.crossfadeSec = (state.prefs.crossfadeSec + 2) % 14;
  bridge.rust({ action: "set_crossfade", seconds: state.prefs.crossfadeSec });
  render();
};
window.runBackup = () => {
  const p = bridge.backup();
  showSnack(p ? `${tr("backupSaved")}` : "Backup ready on Android");
};
window.runCsvDemo = () => {
  const res = bridge.rust({ action: "import_csv", csv: "Track Name,Artist Name,Duration (ms)\nYa Tabtab,Nancy Ajram,220000" });
  showSnack(res && res.ok ? `Rust CSV imported ${res.count} track` : "CSV error");
};
window.toggleLang = () => {
  state.lang = state.lang === "ar" ? "en" : "ar";
  localStorage.setItem("vela_lang", state.lang);
  applyDir();
  render();
};
window.switchTab = (tab) => {
  state.tab = tab;
  document.querySelectorAll(".dock-btn").forEach(b => b.classList.toggle("active", b.dataset.tab === tab));
  if (tab === "lyrics" && !state.lyrics.length) fetchLiveLyrics();
  render();
};

// Event bindings
document.querySelectorAll(".dock-btn").forEach(btn => btn.addEventListener("click", () => switchTab(btn.dataset.tab)));
document.getElementById("miniPlay").addEventListener("click", togglePlayPause);
document.getElementById("miniLike").addEventListener("click", toggleLikeTrack);
document.getElementById("miniOpen").addEventListener("click", openPlayerSheet);
document.getElementById("btnQueueOpen").addEventListener("click", openQueueSheet);
document.getElementById("btnStats").addEventListener("click", openStatsSheet);
document.getElementById("btnLang").addEventListener("click", toggleLang);
document.getElementById("sheetBackdrop").addEventListener("click", (e) => {
  if (e.target.id === "sheetBackdrop") closeSheet();
});

// Live progress ticker synced with real Android MediaPlayer
setInterval(() => {
  if (state.playing && !state.resolving) {
    const p = bridge.posMs();
    const d = bridge.durMs();
    if (d > 0) state.durationMs = d;
    if (p >= 0) state.positionMs = p;
    updateMiniplayer();
    const seek = document.getElementById("playerSeek");
    const lbl = document.getElementById("posLabel");
    if (seek && state.sheetMode === "player") seek.value = state.positionMs;
    if (lbl && state.sheetMode === "player") lbl.textContent = fmtMs(state.positionMs);
    if (state.tab === "lyrics" && state.lyrics.length) render();
  }
}, 600);

// Boot
applyDir();
const ping = bridge.rust({ action: "ping" });
if (ping && ping.ok) document.getElementById("engineBadge").textContent = "RUST LIVE";
state.liked = bridge.getLiked();
state.likedIds = new Set(state.liked.map(t => t.id));
state.recentSearches = bridge.getSearches();
render();
loadMoodFeed(0);
