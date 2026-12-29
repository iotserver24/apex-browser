// Zero-asset live wallpaper engine for the Apex Start Page.
// Strictly stops `requestAnimationFrame` when Game Mode is ON, mode is "none"/"custom",
// canvas is not mounted, or the document is hidden — 0% idle GPU/CPU while gaming.

let rafId: number | null = null;
let currentMode = "";
let currentSpeed = 1;
let currentAccent = "#fa1e4e";
let mouseX = 0.5;
let mouseY = 0.5;
let startTs = 0;

interface Star {
  x: number;
  y: number;
  z: number;
}

interface Node {
  x: number;
  y: number;
  vx: number;
  vy: number;
}

let stars: Star[] = [];
let nodes: Node[] = [];
let rainDrops: number[] = [];

window.addEventListener(
  "pointermove",
  (e) => {
    mouseX = e.clientX / Math.max(1, window.innerWidth);
    mouseY = e.clientY / Math.max(1, window.innerHeight);
  },
  { passive: true },
);

export function stopWallpaper(): void {
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
}

export function startWallpaper(opts: {
  mode: string;
  speed: number;
  accent: string;
  gameMode: boolean;
}): void {
  stopWallpaper();
  currentMode = opts.mode;
  currentSpeed = Math.max(0.2, Math.min(2.5, opts.speed || 1));
  currentAccent = opts.accent || "#fa1e4e";

  if (
    opts.gameMode ||
    document.hidden ||
    !opts.mode ||
    opts.mode === "none" ||
    opts.mode === "custom"
  ) {
    return;
  }

  const canvas = document.getElementById("apex-wallpaper") as HTMLCanvasElement | null;
  if (!canvas) return;
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  const resize = () => {
    const r = canvas.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
    canvas.width = Math.max(1, Math.round(r.width * dpr));
    canvas.height = Math.max(1, Math.round(r.height * dpr));
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    return { w: r.width, h: r.height };
  };

  let size = resize();
  if (stars.length === 0) {
    stars = Array.from({ length: 110 }, () => ({
      x: Math.random() * 2 - 1,
      y: Math.random() * 2 - 1,
      z: Math.random(),
    }));
  }
  if (nodes.length === 0) {
    nodes = Array.from({ length: 38 }, () => ({
      x: Math.random(),
      y: Math.random(),
      vx: (Math.random() - 0.5) * 0.0007,
      vy: (Math.random() - 0.5) * 0.0007,
    }));
  }
  rainDrops = Array.from({ length: Math.max(12, Math.floor(size.w / 24)) }, () =>
    Math.random() * size.h,
  );

  startTs = performance.now();
  let lastResizeCheck = 0;

  const rgb = hexToRgb(currentAccent);

  const frame = (now: number) => {
    if (!document.body.contains(canvas) || document.hidden) {
      stopWallpaper();
      return;
    }
    if (now - lastResizeCheck > 500) {
      lastResizeCheck = now;
      const r = canvas.getBoundingClientRect();
      if (Math.abs(r.width - size.w) > 4 || Math.abs(r.height - size.h) > 4) {
        size = resize();
        rainDrops = Array.from({ length: Math.max(12, Math.floor(size.w / 24)) }, () =>
          Math.random() * size.h,
        );
      }
    }

    const t = ((now - startTs) / 1000) * currentSpeed;
    const { w, h } = size;

    switch (currentMode) {
      case "grid":
        drawGrid(ctx, w, h, t, rgb);
        break;
      case "stars":
        drawStars(ctx, w, h, rgb);
        break;
      case "particles":
        drawParticles(ctx, w, h, rgb);
        break;
      case "matrix":
        drawMatrix(ctx, w, h, rgb);
        break;
      case "waves":
        drawWaves(ctx, w, h, t, rgb);
        break;
      default:
        ctx.clearRect(0, 0, w, h);
    }

    rafId = requestAnimationFrame(frame);
  };

  rafId = requestAnimationFrame(frame);
}

function hexToRgb(hex: string): string {
  const clean = hex.trim().replace("#", "");
  if (clean.length === 6) {
    const r = parseInt(clean.slice(0, 2), 16);
    const g = parseInt(clean.slice(2, 4), 16);
    const b = parseInt(clean.slice(4, 6), 16);
    if (!Number.isNaN(r) && !Number.isNaN(g) && !Number.isNaN(b)) {
      return `${r}, ${g}, ${b}`;
    }
  }
  return "250, 30, 78";
}

function drawGrid(ctx: CanvasRenderingContext2D, w: number, h: number, t: number, rgb: string): void {
  ctx.clearRect(0, 0, w, h);
  const horizon = h * 0.42;

  // Soft horizon glow
  const grad = ctx.createRadialGradient(w * 0.5, horizon, 10, w * 0.5, horizon, Math.max(w, h) * 0.55);
  grad.addColorStop(0, `rgba(${rgb}, 0.22)`);
  grad.addColorStop(1, "rgba(0, 0, 0, 0)");
  ctx.fillStyle = grad;
  ctx.fillRect(0, 0, w, h);

  ctx.strokeStyle = `rgba(${rgb}, 0.22)`;
  ctx.lineWidth = 1;

  // Perspective vertical lines
  const cols = 18;
  const vanishX = w * (0.5 + (mouseX - 0.5) * 0.08);
  for (let i = -cols; i <= cols; i++) {
    ctx.beginPath();
    ctx.moveTo(vanishX + i * 24, horizon);
    ctx.lineTo(vanishX + i * 165, h + 10);
    ctx.stroke();
  }

  // Scrolling horizontal lines
  const speedOff = (t * 0.55) % 1;
  const rows = 14;
  for (let i = 0; i < rows; i++) {
    const p = (i + speedOff) / rows;
    const y = horizon + Math.pow(p, 2.2) * (h - horizon);
    ctx.strokeStyle = `rgba(${rgb}, ${(0.08 + p * 0.26).toFixed(3)})`;
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(w, y);
    ctx.stroke();
  }
}

function drawStars(ctx: CanvasRenderingContext2D, w: number, h: number, rgb: string): void {
  ctx.clearRect(0, 0, w, h);
  const cx = w * (0.5 + (mouseX - 0.5) * 0.14);
  const cy = h * (0.5 + (mouseY - 0.5) * 0.14);
  for (const s of stars) {
    s.z -= 0.0022 * currentSpeed;
    if (s.z <= 0.02) {
      s.x = Math.random() * 2 - 1;
      s.y = Math.random() * 2 - 1;
      s.z = 1;
    }
    const sx = cx + (s.x / s.z) * w * 0.36;
    const sy = cy + (s.y / s.z) * h * 0.36;
    if (sx < 0 || sx > w || sy < 0 || sy > h) continue;
    const alpha = (1 - s.z) * 0.78;
    const rad = (1 - s.z) * 2.1 + 0.4;
    ctx.fillStyle = s.z < 0.35 ? `rgba(${rgb}, ${alpha.toFixed(2)})` : `rgba(235, 240, 255, ${alpha.toFixed(2)})`;
    ctx.beginPath();
    ctx.arc(sx, sy, rad, 0, Math.PI * 2);
    ctx.fill();
  }
}

function drawParticles(ctx: CanvasRenderingContext2D, w: number, h: number, rgb: string): void {
  ctx.clearRect(0, 0, w, h);
  const maxDist = Math.min(155, Math.max(95, w * 0.12));
  for (const n of nodes) {
    n.x += n.vx * currentSpeed;
    n.y += n.vy * currentSpeed;
    if (n.x < 0 || n.x > 1) n.vx *= -1;
    if (n.y < 0 || n.y > 1) n.vy *= -1;
  }
  ctx.lineWidth = 1;
  for (let i = 0; i < nodes.length; i++) {
    const a = nodes[i];
    const ax = a.x * w;
    const ay = a.y * h;
    for (let j = i + 1; j < nodes.length; j++) {
      const b = nodes[j];
      const dx = ax - b.x * w;
      const dy = ay - b.y * h;
      const d = Math.hypot(dx, dy);
      if (d < maxDist) {
        ctx.strokeStyle = `rgba(${rgb}, ${((1 - d / maxDist) * 0.28).toFixed(3)})`;
        ctx.beginPath();
        ctx.moveTo(ax, ay);
        ctx.lineTo(b.x * w, b.y * h);
        ctx.stroke();
      }
    }
    ctx.fillStyle = `rgba(${rgb}, 0.65)`;
    ctx.beginPath();
    ctx.arc(ax, ay, 2, 0, Math.PI * 2);
    ctx.fill();
  }
}

function drawMatrix(ctx: CanvasRenderingContext2D, w: number, h: number, rgb: string): void {
  ctx.fillStyle = "rgba(10, 10, 15, 0.14)";
  ctx.fillRect(0, 0, w, h);
  ctx.fillStyle = `rgba(${rgb}, 0.45)`;
  ctx.font = "12px ui-monospace, monospace";
  const glyphSet = "01APEX79<>/{}";
  for (let i = 0; i < rainDrops.length; i++) {
    const ch = glyphSet[Math.floor(Math.random() * glyphSet.length)];
    const x = i * 24 + 8;
    const y = rainDrops[i];
    ctx.fillText(ch, x, y);
    rainDrops[i] = y > h + Math.random() * 140 ? -12 : y + 12 * Math.max(0.5, currentSpeed * 0.65);
  }
}

function drawWaves(ctx: CanvasRenderingContext2D, w: number, h: number, t: number, rgb: string): void {
  ctx.clearRect(0, 0, w, h);
  for (let layer = 0; layer < 4; layer++) {
    ctx.beginPath();
    const baseY = h * (0.48 + layer * 0.1);
    const amp = 22 + layer * 10;
    const freq = 0.0045 + layer * 0.0014;
    for (let x = 0; x <= w; x += 12) {
      const y =
        baseY +
        Math.sin(x * freq + t * (0.8 + layer * 0.25)) * amp +
        Math.cos(x * freq * 0.6 - t * 0.5) * (amp * 0.45);
      if (x === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.strokeStyle = `rgba(${rgb}, ${(0.28 - layer * 0.05).toFixed(2)})`;
    ctx.lineWidth = 2;
    ctx.stroke();
  }
}
