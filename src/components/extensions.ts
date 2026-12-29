import { icons } from "../icons";
import { escapeHtml, store } from "../state";

export function renderExtensions(): string {
  const s = store.snapshot;
  if (!s) return "";

  const enabledCount = s.extensions.filter((e) => e.enabled).length;

  return `
    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.puzzle()} Installed (${s.extensions.length})</span>
        <span class="badge badge-accent tabular">${enabledCount} active</span>
      </div>
      <p class="control-hint">
        Runs native content scripts & CSS inside every matching WebView with a lightweight <code>chrome.storage.local</code> & <code>chrome.runtime</code> compatibility shim. Supports built-ins, <code>.user.js</code> userscripts, and unpacked MV2/MV3 <code>manifest.json</code> content scripts. Full Chrome Web Store background workers require Chromium.
      </p>
    </div>

    <div style="display:flex;flex-direction:column;gap:8px">
      ${s.extensions
        .map((ext) => {
          const badgeLabel =
            ext.kind === "manifest"
              ? "MV3"
              : ext.kind === "userscript"
                ? "SCRIPT"
                : "CORE";
          const badgeClass =
            ext.kind === "manifest"
              ? "badge-info"
              : ext.kind === "userscript"
                ? "badge-warn"
                : "badge-accent";
          const scopeText = ext.matches.includes("*://*/*")
            ? "All sites"
            : ext.matches[0] || "Custom";

          return `
            <div class="ext-card ${ext.enabled ? "enabled" : ""}">
              <div class="ext-head">
                <span class="ext-name">${escapeHtml(ext.name)}</span>
                <button
                  class="toggle ${ext.enabled ? "on" : ""}"
                  data-action="toggle-extension"
                  data-ext-id="${escapeHtml(ext.id)}"
                  aria-label="Toggle ${escapeHtml(ext.name)}"
                ></button>
              </div>
              <p class="ext-desc">${escapeHtml(ext.description)}</p>
              <div class="ext-head">
                <span class="ext-meta">
                  <span class="badge ${badgeClass}">${badgeLabel}</span>
                  <span class="badge">v${escapeHtml(ext.version)}</span>
                  <span class="control-hint">${escapeHtml(scopeText)}</span>
                </span>
                ${
                  !ext.builtin
                    ? `<button
                        class="icon-btn"
                        style="width:24px;height:24px"
                        data-action="remove-extension"
                        data-ext-id="${escapeHtml(ext.id)}"
                        title="Remove extension"
                        aria-label="Remove ${escapeHtml(ext.name)}"
                      >
                        ${icons.trash()}
                      </button>`
                    : ""
                }
              </div>
            </div>
          `;
        })
        .join("")}
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.folder()} Load Unpacked / Local File</span>
      </div>
      <p class="control-hint">Paste the path to an extension folder containing <code>manifest.json</code> or a local <code>.user.js</code> / <code>.css</code> file.</p>
      <form id="import-ext-path-form" class="field-stack">
        <input
          id="ext-path-input"
          class="gx-input"
          type="text"
          placeholder="/path/to/extension-folder or script.user.js"
          required
        />
        <button class="btn btn-sm" type="submit">Import From Disk</button>
      </form>
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.code()} Quick Userscript / CSS</span>
      </div>
      <form id="add-ext-form" class="field-stack">
        <input id="ext-name-input" class="gx-input" type="text" placeholder="Extension name (optional for ==UserScript==)" />
        <input id="ext-match-input" class="gx-input" type="text" placeholder="URL match (default *://*/*)" />
        <textarea id="ext-js-input" class="gx-textarea" placeholder="// Paste JS or ==UserScript== here..."></textarea>
        <textarea id="ext-css-input" class="gx-textarea" style="min-height:68px" placeholder="/* Optional CSS rules */"></textarea>
        <button class="btn btn-primary btn-sm" type="submit">${icons.plus()} Install Script</button>
      </form>
    </div>
  `;
}
