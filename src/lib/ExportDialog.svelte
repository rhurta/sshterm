<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { homeDir, join } from "@tauri-apps/api/path";
  import { save } from "@tauri-apps/plugin-dialog";
  import { hasMessage, t } from "$lib/i18n/index.svelte";

  let { onclose }: { onclose: () => void } = $props();

  let format = $state<"json" | "ssh_config">("json");
  let busy = $state(false);
  let error = $state("");
  let exportedCount = $state<number | null>(null);
  let skippedCount = $state(0);
  let completedFormat = $state<"json" | "ssh_config" | null>(null);
  let formatEl: HTMLSelectElement | undefined = $state();

  // Focus moves to the format field on open and returns to the opener on close.
  let opener: HTMLElement | null = null;
  onMount(() => {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    formatEl?.focus();
  });
  onDestroy(() => {
    if (opener?.isConnected) opener.focus();
  });

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && !busy) {
      event.preventDefault();
      onclose();
    }
  }

  function errorText(value: string): string {
    const key = "error." + value;
    return hasMessage(key) ? t(key) : t("lock.error.unexpected", { detail: value });
  }

  async function runExport() {
    busy = true;
    error = "";
    try {
      const defaultPath = format === "json"
        ? "sshterm-connections.json"
        : await join(await homeDir(), ".ssh", "config");
      const path = await save(format === "json"
        ? {
            title: t("export.saveDialogTitle"),
            defaultPath,
            filters: [{ name: t("export.json"), extensions: ["json"] }],
          }
        : {
            // OpenSSH config is deliberately named "config" without an extension.
            title: t("export.saveDialogTitle"),
            defaultPath,
          });
      if (!path) return;

      const command = format === "json" ? "conn_export" : "conn_export_ssh_config";
      const report = await invoke<{ connections: number; skipped: number }>(command, { path });
      exportedCount = report.connections;
      skippedCount = report.skipped;
      completedFormat = format;
    } catch (cause) {
      error = errorText(String(cause));
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="backdrop">
  <button class="scrim" tabindex="-1" aria-label={t("export.cancel")} onclick={() => !busy && onclose()}></button>
  <section class="dialog" role="alertdialog" aria-modal="true" aria-labelledby="export-title">
    <header>
      <h2 id="export-title">{t("export.title")}</h2>
    </header>

    {#if exportedCount === null}
      <div class="body">
        <label class="format">
          <span>{t("export.format")}</span>
          <select bind:this={formatEl} bind:value={format} disabled={busy}>
            <option value="json">{t("export.json")}</option>
            <option value="ssh_config">{t("export.sshConfig")}</option>
          </select>
        </label>
        <p class="warning">{format === "json" ? t("export.warning") : t("export.sshConfigWarning")}</p>
        {#if error}
          <p class="error" role="alert">{error}</p>
        {/if}
      </div>
    {:else}
      <div class="body">
        <p class="success" role="status">
          {completedFormat === "json"
            ? t("export.complete", { count: exportedCount })
            : t("export.sshConfigComplete", { count: exportedCount, skipped: skippedCount })}
        </p>
      </div>
    {/if}
    <div class="actions">
      {#if exportedCount === null}
        <button class="secondary" onclick={onclose} disabled={busy}>{t("export.cancel")}</button>
        <button onclick={runExport} disabled={busy}>{busy ? t("console.sending") : t("export.save")}</button>
      {:else}
        <button onclick={onclose}>{t("export.done")}</button>
      {/if}
    </div>
  </section>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 31;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--overlay-scrim);
  }
  .scrim {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    background: transparent;
    cursor: default;
  }
  .dialog {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    gap: 0.8rem;
    width: clamp(380px, 46vw, 820px);
    height: clamp(360px, 74vh, 820px);
    max-width: 96vw;
    max-height: 96vh;
    overflow: hidden;
    padding: 1.25rem;
    box-sizing: border-box;
    color: var(--text);
    background: var(--surface-raised);
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    box-shadow: 0 12px 42px color-mix(in srgb, var(--c-app-bg) 45%, transparent);
  }
  .body {
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.8rem;
  }
  h2 {
    margin: 0;
    font-size: var(--ui-font-title);
    font-weight: 600;
  }
  p {
    margin: 0;
    font-size: var(--ui-font-body);
    line-height: 1.5;
  }
  .format {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
    color: var(--text-secondary);
    font-size: var(--ui-font-body);
  }
  select {
    width: 100%;
    padding: 0.45rem 0.55rem;
    font: inherit;
    color: var(--text);
    background: var(--app-bg);
    border: 1px solid var(--border);
    border-radius: 4px;
  }
  .warning {
    padding: 0.75rem;
    color: var(--warning);
    background: color-mix(in srgb, var(--warning) 10%, var(--surface-raised));
    border: 1px solid color-mix(in srgb, var(--warning) 40%, var(--border));
    border-radius: 5px;
  }
  .error { color: var(--danger); }
  .success { color: var(--success); }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
    flex: 0 0 auto;
  }
  button {
    height: 28px;
    padding: 0 0.8rem;
    box-sizing: border-box;
    font: inherit;
    font-size: var(--ui-font-control);
    font-weight: 500;
    color: var(--accent-contrast);
    background: var(--accent);
    border: 0;
    border-radius: 4px;
    cursor: pointer;
  }
  button.secondary {
    color: var(--text-secondary);
    background: transparent;
    border: 1px solid var(--border);
  }
  button:disabled { opacity: 0.5; cursor: default; }
  button:focus-visible,
  select:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
</style>
