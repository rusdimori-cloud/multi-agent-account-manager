// Transisi tampilan untuk UI yang dirender ulang penuh (innerHTML).
// Aplikasi menggambar ulang seluruh layar setiap state berubah, jadi animasi masuk
// CSS biasa akan terulang di setiap render dan terlihat berkedip. Modul ini
// mengamati hasil render lalu:
//  1. memberi kelas transisi hanya pada render pertama sebuah tampilan baru
//     (pindah tab, buka chat, kembali ke daftar);
//  2. menandai lapisan melayang yang sudah tampil (menu, toast) dengan
//     data-k-seen agar animasi masuknya tidak diputar ulang.
// Tidak ada state aplikasi yang dibaca atau diubah.

const ONCE_SELECTORS = [".mobile-quick-menu", ".wx-plus-menu", ".wx-top-toast", ".download-toast"];

let lastView = "";
const shownOverlays = new Set<string>();

function currentView(): { key: string; kind: "tab" | "stage" | "desktop" | "none" } {
  const mobile = document.querySelector(".wx-mobile");
  if (mobile) {
    const stage = mobile.querySelector<HTMLElement>(":scope > .group-chat-stage .group-messages, :scope > main.group-chat-stage");
    if (stage) {
      const scroll = mobile.querySelector<HTMLElement>(".group-messages[data-chat-scroll-key]");
      return { key: `stage:${scroll?.dataset.chatScrollKey ?? ""}`, kind: "stage" };
    }
    const tab = mobile.querySelector<HTMLElement>(".mobile-nav-item.active");
    return { key: `tab:${tab?.dataset.mobileTab ?? ""}`, kind: "tab" };
  }
  const desktopStage = document.querySelector<HTMLElement>(".wx-desktop .group-messages[data-chat-scroll-key]");
  if (desktopStage) return { key: `desk:${desktopStage.dataset.chatScrollKey ?? ""}`, kind: "desktop" };
  return { key: "", kind: "none" };
}

function applyViewTransition(): void {
  const view = currentView();
  if (!view.key || view.key === lastView) return;
  const previous = lastView;
  lastView = view.key;
  if (!previous) return; // render pertama aplikasi: tanpa animasi

  if (view.kind === "stage" && previous.startsWith("tab:")) {
    document.querySelector(".wx-mobile > .group-chat-stage, .wx-mobile main.group-chat-stage")?.classList.add("k-view-push");
  } else if (view.kind === "tab" && previous.startsWith("stage:")) {
    document.querySelector(".wx-mobile .mobile-im-body")?.classList.add("k-view-pop");
  } else if (view.kind === "tab") {
    document.querySelector(".wx-mobile .mobile-im-body")?.classList.add("k-view-fade");
  } else if (view.kind === "desktop") {
    document.querySelector(".wx-desktop .group-messages")?.classList.add("k-view-fade");
  }
}

function markSeenOverlays(): void {
  for (const selector of ONCE_SELECTORS) {
    const el = document.querySelector<HTMLElement>(selector);
    if (!el) {
      shownOverlays.delete(selector);
      continue;
    }
    if (shownOverlays.has(selector)) el.dataset.kSeen = "1";
    else shownOverlays.add(selector);
  }
}

let started = false;

export function initViewMotion(): void {
  if (started || typeof document === "undefined") return;
  started = true;
  let scheduled = false;
  const observer = new MutationObserver(() => {
    if (scheduled) return;
    scheduled = true;
    queueMicrotask(() => {
      scheduled = false;
      markSeenOverlays();
      applyViewTransition();
    });
  });
  observer.observe(document.body, { childList: true, subtree: true });
}
