// Ikon animasi Gentleface (MIT, lihat icons/LICENSE-gentleface.txt).
// Ikon dirender sebagai string SVG inline agar ikut warna teks (currentColor).
// Animasinya native SVG (SMIL): diam di pose istirahat, lalu diputar sekali saat
// hover, fokus keyboard, ditekan, atau saat elemen menjadi terpilih.

const RAW = import.meta.glob("./icons/*.svg", { query: "?raw", import: "default", eager: true }) as Record<
  string,
  string
>;

/** Rentang gerak tiap ikon [mulai, selesai] dalam detik, dari index.json Gentleface. */
const FRAMES: Record<string, [number, number]> = {
  "alert-triangle-drop": [0.2, 2.1],
  "apps-gather": [0.25, 1.85],
  "bolt-strike": [0.3, 1.4],
  "book-open-turn": [0.25, 2.3],
  "bookmark-drop": [0.2, 2.3],
  "bots-chat": [0.3, 3.05],
  "brain-pulse": [0.2, 1.95],
  "check-write": [0.25, 1.3],
  "chevron-left-swim": [0.25, 1.6],
  "chevron-right-walk": [0.25, 1.6],
  "chevron-toggle": [0.3, 2.1],
  "command-palette-type": [0.2, 2.05],
  "copy-slide": [0.25, 2],
  "download-absorb": [0.2, 2],
  "export-recoil": [0.25, 2],
  "family-greet": [0.25, 2.05],
  "filter-drip": [0.2, 2.1],
  "globe-spin": [0.3, 3],
  "grip-vertical-drag": [0.25, 2.1],
  "heart-beat": [0.2, 1.35],
  "history-rewind": [0.25, 2.2],
  "info-drop": [0.2, 2.2],
  "layout-dashboard-load": [0.25, 1.55],
  "loader-step": [0.3, 2.2],
  "message-dots-hop": [0.25, 2.1],
  "messages-reply": [0.2, 2.25],
  "monitor-window": [0.25, 2.4],
  "moon-star-twinkle": [0.25, 2.4],
  "more-horizontal-wave": [0.25, 1.85],
  "paperclip-write": [0.2, 2.55],
  "pencil-write": [0.25, 2.65],
  "refresh-chase": [0.2, 2.05],
  "reply-cast": [0.2, 1.9],
  "scan-qr-code-read": [0.25, 3.3],
  "search-scan": [0.25, 2.6],
  "settings-ratchet": [0.25, 2.1],
  "sidebar-collapse-slide": [0.25, 2.55],
  "sidebar-right-collapse-close": [0.2, 2.7],
  "sidebar-right-expand-open": [0.2, 2.6],
  "sliders-move": [0.3, 2.4],
  "sort-swap": [0.25, 2.05],
  "stop-circle-latch": [0.3, 1.9],
  "sun-dim-dim": [0.25, 2.4],
  "sync-chase": [0.25, 2],
  "terminal-type": [0.25, 3.15],
  "trash-drop": [0.2, 1.8],
  "user-star-proud": [0.25, 1.8],
  "user-switch-swap": [0.25, 1.55],
  "window-maximize-grow": [0.25, 2.5],
  "window-minimize-shrink": [0.25, 2.45],
};

export type GfIconName = keyof typeof FRAMES;

function raw(name: string): string {
  const text = RAW[`./icons/${name}.svg`];
  if (!text) throw new Error(`Ikon Gentleface tidak ditemukan: ${name}`);
  return text.trim();
}

/** SVG Gentleface sebagai string, siap disisipkan ke template HTML. */
export function gfIcon(name: GfIconName, size = 18, className = ""): string {
  return raw(name).replace(
    /^<svg\b/,
    `<svg class="gf${className ? ` ${className}` : ""}" data-gf="${name}" aria-hidden="true" focusable="false"`
  ).replace(/\swidth="16"\s+height="16"/, ` width="${size}" height="${size}"`);
}

/** Ikon statis dengan gaya garis yang sama (untuk bentuk yang tidak ada di set animasi). */
export function gfStatic(paths: string, size = 18, className = ""): string {
  return `<svg class="gf gf-static${className ? ` ${className}` : ""}" aria-hidden="true" focusable="false" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="1.001" stroke-linecap="round" stroke-linejoin="round">${paths}</svg>`;
}

export const GF_PLUS_PATHS = `<path d="M8 3v10"/><path d="M3 8h10"/>`;
export const GF_X_PATHS = `<path d="M4 4l8 8"/><path d="M12 4l-8 8"/>`;

// ---------------------------------------------------------------------------
// Kontrol gerak
// ---------------------------------------------------------------------------

const timers = new WeakMap<SVGSVGElement, number>();
const reducedQuery =
  typeof window !== "undefined" && window.matchMedia ? window.matchMedia("(prefers-reduced-motion: reduce)") : null;

function calm(): boolean {
  return Boolean(reducedQuery?.matches) || document.documentElement.dataset.reduceMotion === "true";
}

function rest(svg: SVGSVGElement): void {
  const t = timers.get(svg);
  if (t) window.clearTimeout(t);
  timers.delete(svg);
  try {
    svg.pauseAnimations();
    svg.setCurrentTime(0);
  } catch {
    // SVG tanpa dukungan SMIL: biarkan statis.
  }
}

/** Putar bagian gerak sekali lalu kembali ke pose istirahat. */
export function playIcon(svg: SVGSVGElement): void {
  const name = svg.dataset.gf;
  if (!name || calm()) return;
  const frames = FRAMES[name];
  if (!frames) return;
  if (timers.has(svg)) return; // sedang berputar, jangan diulang dari awal
  try {
    svg.setCurrentTime(frames[0]);
    svg.unpauseAnimations();
  } catch {
    return;
  }
  timers.set(
    svg,
    window.setTimeout(() => {
      timers.delete(svg);
      rest(svg);
    }, (frames[1] - frames[0]) * 1000)
  );
}

/** Ikon status (memuat, sedang mengetik): bergerak terus selama terlihat. */
function loopIcon(svg: SVGSVGElement): void {
  if (calm()) {
    rest(svg);
    return;
  }
  try {
    svg.unpauseAnimations();
  } catch {
    // abaikan
  }
}

const HOST_SELECTOR =
  "button, a, [role='button'], [role='tab'], [role='menuitem'], label, .wx-rail-btn, .mobile-nav-item, .me-cell, .wx-plus-item";

function hostIcons(host: Element): SVGSVGElement[] {
  return Array.from(host.querySelectorAll<SVGSVGElement>("svg.gf[data-gf]")).slice(0, 2);
}

function hostKey(host: Element): string {
  if (host.id) return `#${host.id}`;
  const attrs = Array.from(host.attributes)
    .filter((a) => a.name.startsWith("data-") && !a.name.startsWith("data-gf"))
    .map((a) => `${a.name}=${a.value}`)
    .join("&");
  return `${host.tagName}.${host.className}|${attrs}`;
}

let previousSelected = new Set<string>();

function settle(root: ParentNode): void {
  root.querySelectorAll<SVGSVGElement>("svg.gf[data-gf]").forEach((svg) => {
    if (svg.classList.contains("gf-loop")) loopIcon(svg);
    else if (!timers.has(svg)) rest(svg);
  });
}

/** Elemen yang baru menjadi terpilih memutar ikonnya sekali. */
function announceSelection(): void {
  const selected = document.querySelectorAll<HTMLElement>(
    ".mobile-nav-item.active, .wx-rail-btn.active, .settings-nav-item.active, [role='tab'][aria-selected='true']"
  );
  const next = new Set<string>();
  selected.forEach((host) => {
    const key = hostKey(host);
    next.add(key);
    if (previousSelected.size > 0 && !previousSelected.has(key)) {
      hostIcons(host).forEach(playIcon);
    }
  });
  previousSelected = next;
}

let started = false;

export function initIconMotion(): void {
  if (started || typeof document === "undefined") return;
  started = true;

  let scheduled = false;
  const observer = new MutationObserver(() => {
    if (scheduled) return;
    scheduled = true;
    queueMicrotask(() => {
      scheduled = false;
      settle(document);
      announceSelection();
    });
  });
  observer.observe(document.body, { childList: true, subtree: true });
  settle(document);

  const onEnter = (event: Event): void => {
    const target = event.target as Element | null;
    const host = target?.closest?.(HOST_SELECTOR);
    if (!host) return;
    const related = (event as PointerEvent).relatedTarget as Node | null;
    if (related && host.contains(related)) return;
    hostIcons(host).forEach(playIcon);
  };

  document.addEventListener(
    "pointerover",
    (event) => {
      if ((event as PointerEvent).pointerType === "mouse") onEnter(event);
    },
    true
  );
  document.addEventListener(
    "pointerdown",
    (event) => {
      if ((event as PointerEvent).pointerType !== "mouse") onEnter(event);
    },
    true
  );
  document.addEventListener(
    "focusin",
    (event) => {
      const target = event.target as Element | null;
      if (target?.matches?.(":focus-visible")) onEnter(event);
    },
    true
  );

  reducedQuery?.addEventListener?.("change", () => settle(document));
}
