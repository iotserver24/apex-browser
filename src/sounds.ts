// Zero-asset synthesized GX Sound FX via Web Audio API.
// Uses negligible RAM and respects Game Mode & user volume controls.

let ctx: AudioContext | null = null;

function getCtx(): AudioContext | null {
  if (typeof window === "undefined") return null;
  if (!ctx) {
    const AudioCtx =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext?: typeof AudioContext })
        .webkitAudioContext;
    if (!AudioCtx) return null;
    ctx = new AudioCtx();
  }
  if (ctx.state === "suspended") {
    ctx.resume().catch(() => undefined);
  }
  return ctx;
}

export type SoundKind = "click" | "tab" | "toggle" | "power" | "alert" | "clean";

export function playSound(
  kind: SoundKind,
  enabled: boolean,
  volume: number,
  gameMode: boolean,
): void {
  if (!enabled || gameMode || volume <= 0.01) return;
  const ac = getCtx();
  if (!ac) return;

  const now = ac.currentTime;
  const gain = ac.createGain();
  const osc = ac.createOscillator();
  const level = Math.min(0.28, Math.max(0.01, volume * 0.22));

  osc.connect(gain);
  gain.connect(ac.destination);

  switch (kind) {
    case "click":
      osc.type = "triangle";
      osc.frequency.setValueAtTime(520, now);
      osc.frequency.exponentialRampToValueAtTime(220, now + 0.04);
      gain.gain.setValueAtTime(level * 0.7, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.045);
      osc.start(now);
      osc.stop(now + 0.05);
      break;
    case "tab":
      osc.type = "sine";
      osc.frequency.setValueAtTime(420, now);
      osc.frequency.exponentialRampToValueAtTime(660, now + 0.055);
      gain.gain.setValueAtTime(level * 0.6, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.065);
      osc.start(now);
      osc.stop(now + 0.07);
      break;
    case "toggle":
      osc.type = "square";
      osc.frequency.setValueAtTime(300, now);
      osc.frequency.exponentialRampToValueAtTime(540, now + 0.05);
      gain.gain.setValueAtTime(level * 0.28, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.06);
      osc.start(now);
      osc.stop(now + 0.065);
      break;
    case "power":
      osc.type = "sawtooth";
      osc.frequency.setValueAtTime(180, now);
      osc.frequency.exponentialRampToValueAtTime(480, now + 0.14);
      gain.gain.setValueAtTime(level * 0.3, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.18);
      osc.start(now);
      osc.stop(now + 0.2);
      break;
    case "clean":
      osc.type = "sine";
      osc.frequency.setValueAtTime(640, now);
      osc.frequency.exponentialRampToValueAtTime(980, now + 0.12);
      gain.gain.setValueAtTime(level * 0.55, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.16);
      osc.start(now);
      osc.stop(now + 0.17);
      break;
    case "alert":
      osc.type = "triangle";
      osc.frequency.setValueAtTime(380, now);
      osc.frequency.setValueAtTime(290, now + 0.08);
      gain.gain.setValueAtTime(level * 0.65, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.18);
      osc.start(now);
      osc.stop(now + 0.19);
      break;
  }
}
