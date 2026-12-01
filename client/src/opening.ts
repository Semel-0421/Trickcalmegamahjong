import "./styles/opening.css";

/** Plays the opening video once per page load (client/public/opening/). Resolves when done or absent. */
export async function playOpening(doc: Document = document, src = "/opening/opening.mp4"): Promise<void> {
  try {
    const res = await fetch(src, { method: "HEAD" });
    if (!res.ok || !(res.headers.get("content-type") ?? "").startsWith("video/")) return;
  } catch {
    return;
  }
  return new Promise<void>((resolve) => {
    const overlay = doc.createElement("div");
    overlay.className = "opening";
    const btn = doc.createElement("button");
    btn.className = "opening-start";
    btn.textContent = "탭해서 시작";
    overlay.appendChild(btn);
    doc.body.appendChild(overlay);

        const skip = doc.createElement("button");
    skip.className = "opening-skip";
    skip.textContent = "스킵 ▶▶";
    const swallow = (e: Event) => {
      e.stopPropagation(); e.preventDefault();
      if (e.type === "click" && e.target === skip) finish();
    };
    const events = ["click", "pointerdown", "keydown"];
    let timer: ReturnType<typeof setTimeout> | undefined;
    const finish = () => {
      clearTimeout(timer);
      events.forEach((t) => doc.removeEventListener(t, swallow, true));
      overlay.remove();
      resolve();
    };

    btn.addEventListener("click", () => {
      btn.remove();
      events.forEach((t) => doc.addEventListener(t, swallow, true));
      const video = doc.createElement("video");
      video.className = "opening-video";
      video.playsInline = true;
      video.src = src;
      video.addEventListener("ended", finish);
      video.addEventListener("error", finish);
      overlay.appendChild(video);
      overlay.appendChild(skip);
      timer = setTimeout(finish, 40000);
      video.play().catch(finish);
    }, { once: true });
  });
}
