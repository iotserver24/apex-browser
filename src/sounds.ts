// Zero-asset synthesized GX/Apex Sound FX via Web Audio API.
// Supports 4 real sound packs: mechanical, synth, console, minimal.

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
export type SoundPack = "mechanical" | "synth" | "console" | "minimal";

export function playSound(
  kind: SoundKind,
  enabled: boolean,
  volume: number,
  gameMode: boolean,
  pack: string = "mechanical",
): void {
  if (!enabled || gameMode || volume <= 0.01) return;
  const ac = getCtx();
  if (!ac) return;

  const now = ac.currentTime;
  const gain = ac.createGain();
  const osc = ac.createOscillator();
  const level = Math.min(0.28, Math.max(0.01, volume * 0.22));
  const p = (pack || "mechanical") as SoundPack;

  // Pack-specific pitch multiplier & oscillator character
  const mult = p === "synth" ? 1.25 : p === "console" ? 0.85 : p === "minimal" ? 1.0 : 1.0;
  const baseGain = p === "minimal" ? level * 0.4 : level;
  const wave: OscillatorType =
    p === "synth"
      ? "sine"
      : p === "console"
        ? "square"
        : p === "minimal"
          ? "sine"
          : "triangle";

  osc.connect(gain);
  gain.connect(ac.destination);

  switch (kind) {
    case "click":
      osc.type = wave;
      osc.frequency.setValueAtTime(520 * mult, now);
      osc.frequency.exponentialRampToValueAtTime(220 * mult, now + 0.04);
      gain.gain.setValueAtTime(baseGain * 0.65, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.045);
      osc.start(now);
      osc.stop(now + 0.05);
      break;
    case "tab":
      osc.type = p === "console" ? "triangle" : "sine";
      osc.frequency.setValueAtTime(420 * mult, now);
      osc.frequency.exponentialRampToValueAtTime(680 * mult, now + 0.055);
      gain.gain.setValueAtTime(baseGain * 0.58, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.065);
      osc.start(now);
      osc.stop(now + 0.07);
      break;
    case "toggle":
      osc.type = p === "minimal" ? "sine" : "square";
      osc.frequency.setValueAtTime(300 * mult, now);
      osc.frequency.exponentialRampToValueAtTime(560 * mult, now + 0.05);
      gain.gain.setValueAtTime(baseGain * (p === "minimal" ? 0.5 : 0.25), now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.06);
      osc.start(now);
      osc.stop(now + 0.065);
      break;
    case "power":
      osc.type = p === "minimal" ? "triangle" : "sawtooth";
      osc.frequency.setValueAtTime(180 * mult, now);
      osc.frequency.exponentialRampToValueAtTime(510 * mult, now + 0.14);
      gain.gain.setValueAtTime(baseGain * 0.28, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.18);
      osc.start(now);
      osc.stop(now + 0.2);
      break;
    case "clean":
      osc.type = "sine";
      osc.frequency.setValueAtTime(640 * mult, now);
      osc.frequency.exponentialRampToValueAtTime(1020 * mult, now + 0.12);
      gain.gain.setValueAtTime(baseGain * 0.5, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.16);
      osc.start(now);
      osc.stop(now + 0.17);
      break;
    case "alert":
      osc.type = wave;
      osc.frequency.setValueAtTime(380 * mult, now);
      osc.frequency.setValueAtTime(280 * mult, now + 0.08);
      gain.gain.setValueAtTime(baseGain * 0.6, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.18);
      osc.start(now);
      osc.stop(now + 0.19);
      break;
  }
}
