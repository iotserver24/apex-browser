import { icons } from "../icons";
import { escapeHtml, formatAge, formatRate, isInternalUrl, store } from "../state";

function sliderPct(value: number, min: number, max: number): string {
  const clamped = Math.min(max, Math.max(min, value));
  return `${Math.round(((clamped - min) / (max - min)) * 100)}%`;
}

export function renderGxControl(): string {
  const s = store.snapshot;
  if (!s) return "";

  const l = s.gxLimits;
  const t = s.telemetry;
  const chromeBase = Math.max(t.estimatedChromiumMb, t.apexRamMb, 320);
  const apexPct = Math.min(100, Math.round((t.apexRamMb / chromeBase) * 100));

  const externalTabs = [...s.tabs]
    .filter((tab) => !isInternalUrl(tab.url))
    .sort((a, b) => b.estimatedRamMb - a.estimatedRamMb || a.lastActiveAt - b.lastActiveAt);

  return `
    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.ram()} Apex vs Chromium</span>
        <span class="control-value tabular" data-live="ctrl-procs">${t.apexProcessCount} proc</span>
      </div>
      <div class="compare-bar">
        <div class="compare-row-label">
          <span>Apex (measured PSS)</span>
          <strong class="tabular" data-live="ctrl-apex-ram" style="color:var(--accent-text)">${t.apexRamMb} MB</strong>
        </div>
        <div class="compare-track">
          <div class="compare-fill" data-live="ctrl-apex-bar" style="width:${apexPct}%"></div>
        </div>
      </div>
      <div class="compare-bar">
        <div class="compare-row-label">
          <span>Est. Chromium baseline</span>
          <strong class="tabular" data-live="ctrl-chrome-ram">${t.estimatedChromiumMb} MB</strong>
        </div>
        <div class="compare-track">
          <div class="compare-fill muted" style="width:100%"></div>
        </div>
      </div>
      <p class="control-hint">Uses Linux Proportional Set Size (no double-counted shared libs/threads) + tab hibernation.</p>
      <div id="ctrl-proc-list" style="display:flex;flex-direction:column;gap:4px;margin-top:2px">
        ${(t.processes ?? [])
          .map(
            (p) => `
          <div class="field-row" style="font-size:11px">
            <span style="color:var(--text-secondary);overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${escapeHtml(p.name)}</span>
            <span class="tabular" style="font-family:var(--font-mono);color:var(--text-muted)">${p.ramMb} MB · ${p.cpuPct.toFixed(1)}%</span>
          </div>`,
          )
          .join("")}
      </div>
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.ram()} RAM Limiter</span>
        <button
          class="toggle ${l.ramLimiterEnabled ? "on" : ""}"
          data-action="toggle-limit"
          data-field="ramLimiterEnabled"
          aria-label="Toggle RAM Limiter"
        ></button>
      </div>
      <canvas id="spark-ram" class="sparkline-canvas"></canvas>
      <div class="field-row">
        <span class="control-hint">Soft cap (hibernates LRU tabs)</span>
        <span class="control-value tabular" id="val-ram-soft">${l.ramSoftMb} MB</span>
      </div>
      <input
        class="gx-slider"
        type="range"
        min="512"
        max="6144"
        step="128"
        value="${l.ramSoftMb}"
        style="--pct:${sliderPct(l.ramSoftMb, 512, 6144)}"
        data-limit-slider="ramSoftMb"
        data-label-id="val-ram-soft"
        data-unit=" MB"
        ${l.ramLimiterEnabled ? "" : "disabled"}
      />
      <div class="field-row">
        <span class="control-hint">Hard cap (includes pinned)</span>
        <span class="control-value tabular" id="val-ram-hard">${l.ramHardMb} MB</span>
      </div>
      <input
        class="gx-slider"
        type="range"
        min="768"
        max="8192"
        step="128"
        value="${l.ramHardMb}"
        style="--pct:${sliderPct(l.ramHardMb, 768, 8192)}"
        data-limit-slider="ramHardMb"
        data-label-id="val-ram-hard"
        data-unit=" MB"
        ${l.ramLimiterEnabled ? "" : "disabled"}
      />
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.cpu()} CPU Limiter</span>
        <button
          class="toggle ${l.cpuLimiterEnabled ? "on" : ""}"
          data-action="toggle-limit"
          data-field="cpuLimiterEnabled"
          aria-label="Toggle CPU Limiter"
        ></button>
      </div>
      <div class="field-row">
        <span class="control-hint">Apex CPU: <strong class="tabular" data-live="ctrl-cpu">${t.apexCpuPct.toFixed(1)}%</strong> (sys <span class="tabular" data-live="ctrl-sys-cpu">${t.systemCpuPct.toFixed(0)}%</span>)</span>
        <span class="control-value tabular" id="val-cpu-cap">${l.cpuLimitPct}%</span>
      </div>
      <input
        class="gx-slider"
        type="range"
        min="15"
        max="100"
        step="5"
        value="${l.cpuLimitPct}"
        style="--pct:${sliderPct(l.cpuLimitPct, 15, 100)}"
        data-limit-slider="cpuLimitPct"
        data-label-id="val-cpu-cap"
        data-unit="%"
        ${l.cpuLimiterEnabled ? "" : "disabled"}
      />
      <p class="control-hint">Applies cooperative timer throttling to background child WebViews.</p>
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.network()} Network Monitor</span>
        <button
          class="toggle ${l.networkLimiterEnabled ? "on" : ""}"
          data-action="toggle-limit"
          data-field="networkLimiterEnabled"
          aria-label="Toggle Network Limit preference"
        ></button>
      </div>
      <canvas id="spark-net" class="sparkline-canvas"></canvas>
      <div class="field-row">
        <span class="control-hint">RX <strong class="tabular" data-live="ctrl-net-rx">${formatRate(t.netRxKbps)}</strong> · TX <strong class="tabular" data-live="ctrl-net-tx">${formatRate(t.netTxKbps)}</strong></span>
        <span class="control-value tabular" id="val-net-cap">${formatRate(l.networkLimitKbps)}</span>
      </div>
      <input
        class="gx-slider"
        type="range"
        min="256"
        max="20480"
        step="256"
        value="${l.networkLimitKbps}"
        style="--pct:${sliderPct(l.networkLimitKbps, 256, 20480)}"
        data-limit-slider="networkLimitKbps"
        data-label-id="val-net-cap"
        data-unit=" KB/s"
        ${l.networkLimiterEnabled ? "" : "disabled"}
      />
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.sleep()} Auto-Sleep Policy</span>
        <select class="gx-select" style="width:118px" data-action="change-auto-sleep">
          ${[0, 1, 5, 10, 15, 30, 60]
            .map(
              (m) => `<option value="${m}" ${l.autoSleepMinutes === m ? "selected" : ""}>${m === 0 ? "Never" : `${m} min`}</option>`,
            )
            .join("")}
        </select>
      </div>
      <button class="btn btn-sm" data-action="sleep-bg">
        ${icons.sleep()} Sleep Background Tabs Now
      </button>
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.zap()} Hot Tabs Killer</span>
        <span class="control-value tabular">${externalTabs.length} tabs</span>
      </div>
      ${
        externalTabs.length === 0
          ? `<div class="empty-state" style="padding:12px">No external web tabs open yet.</div>`
          : externalTabs
              .map(
                (tab) => `
              <div class="hot-tab-row">
                <div class="hot-tab-info">
                  <span class="hot-tab-title">${escapeHtml(tab.title)}</span>
                  <span class="hot-tab-meta tabular">
                    ${tab.sleeping ? "Hibernated (0 MB)" : `~${tab.estimatedRamMb} MB`} · ${formatAge(tab.lastActiveAt)}
                  </span>
                </div>
                ${
                  tab.sleeping
                    ? `<button class="btn btn-sm" data-action="wake-tab" data-tab-id="${escapeHtml(tab.id)}">Wake</button>`
                    : `<button class="btn btn-sm" data-action="sleep-tab" data-tab-id="${escapeHtml(tab.id)}" title="Hibernate WebView to free RAM">${icons.sleep()}</button>`
                }
                <button class="icon-btn" style="width:26px;height:26px" data-action="close-tab" data-tab-id="${escapeHtml(tab.id)}" title="Kill tab">
                  ${icons.close()}
                </button>
              </div>`,
              )
              .join("")
      }
    </div>
  `;
}

export function drawSparklines(): void {
  const ramCanvas = document.getElementById("spark-ram") as HTMLCanvasElement | null;
  const netCanvas = document.getElementById("spark-net") as HTMLCanvasElement | null;
  const hist = store.telemetryHistory;
  const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#fa1e4e";

  if (ramCanvas) {
    const soft = store.snapshot?.gxLimits.ramSoftMb ?? 1536;
    const vals = hist.map((p) => p.apexRamMb);
    const maxVal = Math.max(soft * 1.1, ...vals, 256);
    paintLine(ramCanvas, vals, maxVal, accent, store.snapshot?.gxLimits.ramLimiterEnabled ? soft : null);
  }

  if (netCanvas) {
    const vals = hist.map((p) => p.netRxKbps);
    const maxVal = Math.max(200, ...vals);
    paintLine(netCanvas, vals, maxVal, "#38bdf8", null);
  }
}

function paintLine(
  canvas: HTMLCanvasElement,
  values: number[],
  maxVal: number,
  color: string,
  threshold: number | null,
): void {
  const rect = canvas.getBoundingClientRect();
  if (rect.width < 10 || rect.height < 10) return;

  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  canvas.width = Math.round(rect.width * dpr);
  canvas.height = Math.round(rect.height * dpr);
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  ctx.scale(dpr, dpr);
  const w = rect.width;
  const h = rect.height;
  ctx.clearRect(0, 0, w, h);

  // Subtle horizontal grid
  ctx.strokeStyle = "rgba(255,255,255,0.06)";
  ctx.lineWidth = 1;
  for (let i = 1; i <= 2; i++) {
    const gy = (h / 3) * i;
    ctx.beginPath();
    ctx.moveTo(0, gy);
    ctx.lineTo(w, gy);
    ctx.stroke();
  }

  if (threshold !== null && maxVal > 0) {
    const ty = h - (threshold / maxVal) * (h - 8) - 4;
    ctx.save();
    ctx.setLineDash([4, 4]);
    ctx.strokeStyle = "rgba(245,166,35,0.65)";
    ctx.beginPath();
    ctx.moveTo(0, ty);
    ctx.lineTo(w, ty);
    ctx.stroke();
    ctx.restore();
  }

  if (values.length < 2) return;

  const step = w / Math.max(1, values.length - 1);
  ctx.beginPath();
  values.forEach((v, idx) => {
    const x = idx * step;
    const y = h - Math.min(1, v / maxVal) * (h - 8) - 4;
    if (idx === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = color;
  ctx.lineWidth = 1.75;
  ctx.lineJoin = "round";
  ctx.stroke();

  ctx.lineTo(w, h);
  ctx.lineTo(0, h);
  ctx.closePath();
  const grad = ctx.createLinearGradient(0, 0, 0, h);
  grad.addColorStop(0, `${color}38`);
  grad.addColorStop(1, `${color}00`);
  ctx.fillStyle = grad;
  ctx.fill();
}
