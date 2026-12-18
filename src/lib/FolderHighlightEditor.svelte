<script lang="ts">
  import { onMount, tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n/index.svelte";
  import type { HighlightRuleSetStatus, TreeNode } from "$lib/types";

  let {
    folder,
    oncancel,
    onsave,
  }: {
    folder: Extract<TreeNode, { type: "folder" }>;
    oncancel: () => void;
    onsave: (id: string, highlight: string[]) => Promise<string | null>;
  } = $props();

  let ruleSets = $state<HighlightRuleSetStatus[]>([]);
  let selected = $state<string[]>([]);
  let query = $state("");
  let searchInput = $state<HTMLInputElement | null>(null);
  let error = $state("");
  let saving = $state(false);
  let filtered = $derived.by(() => {
    const needle = query.trim().toLocaleLowerCase();
    return ruleSets.filter((item) => !needle || item.name.toLocaleLowerCase().includes(needle) || item.file.toLocaleLowerCase().includes(needle));
  });

  onMount(async () => {
    selected = [...(folder.highlight ?? [])];
    try { ruleSets = await invoke<HighlightRuleSetStatus[]>("highlight_list"); }
    catch (e) { error = String(e); }
    await tick();
    searchInput?.focus();
  });

  function toggle(name: string) {
    selected = selected.includes(name) ? selected.filter((item) => item !== name) : [...selected, name];
  }

  async function save() {
    if (saving) return;
    saving = true;
    error = "";
    try {
      const failure = await onsave(folder.id, selected);
      if (failure) error = failure;
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
  }
</script>

<div class="backdrop">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="folder-highlight-title" tabindex="-1" onkeydown={(event) => { if (event.key === "Escape") oncancel(); }}>
    <div class="head">
      <h2 id="folder-highlight-title">{t("folder.highlightTitle", { name: folder.name })}</h2>
      <button class="close" aria-label={t("workspace.close")} title={t("workspace.close")} onclick={oncancel}>×</button>
    </div>
    <p class="hint">{t("folder.highlightHint")}</p>
    <input bind:this={searchInput} bind:value={query} type="search" placeholder={t("editor.highlightSearch")} aria-label={t("editor.highlightSearch")} autocomplete="off" />
    <div class="list">
      {#each filtered as item (item.file)}
        <label class="choice">
          <input type="checkbox" checked={selected.includes(item.name)} disabled={!item.valid} onchange={() => toggle(item.name)} />
          <span class="rule-name">{item.name} <small>({item.rule_count})</small></span>
          {#if !item.valid}<small class="error">{item.error}</small>{/if}
        </label>
      {:else}
        <p class="hint">{query.trim() ? t("editor.highlightNoMatches") : t("editor.highlightNone")}</p>
      {/each}
    </div>
    <p class="hint">{t("folder.highlightInheritance")}</p>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="actions">
      <button class="primary" disabled={saving} onclick={save}>{t("editor.save")}</button>
      <button class="ghost" onclick={oncancel}>{t("editor.cancel")}</button>
    </div>
  </div>
</div>

<style>
  .backdrop { position:fixed; inset:0; z-index:40; display:grid; place-items:center; padding:16px; background:var(--overlay-scrim); }
  .dialog { width:clamp(380px,46vw,820px); height:clamp(360px,74vh,820px); max-width:96vw; max-height:96vh; display:flex; flex-direction:column; gap:12px; padding:16px; box-sizing:border-box; overflow:hidden; background:var(--surface-raised); border:1px solid var(--border); border-radius:6px; color:var(--text); }
  .head,.actions { display:flex; align-items:center; justify-content:space-between; gap:.5rem; }
  h2 { margin:0; font-size: var(--ui-font-title); font-weight:600; }
  .hint { margin:0; color:var(--muted); font-size: var(--ui-font-control); line-height:1.45; }
  input[type="search"] { width:100%; height:28px; box-sizing:border-box; padding:0 8px; color:var(--text); background:var(--app-bg); border:1px solid var(--border); border-radius:4px; font:inherit; font-size: var(--ui-font-body); }
  input[type="search"]:focus-visible { outline:2px solid var(--accent); outline-offset:2px; border-color:var(--accent); }
  .list { flex:1 1 auto; min-height:0; overflow-y:auto; display:flex; flex-direction:column; gap:.4rem; }
  .choice { display:grid; grid-template-columns:auto 1fr; gap:.35rem .55rem; align-items:center; font-size: var(--ui-font-body); }
  .choice input { accent-color:var(--accent); }
  .rule-name small { color:var(--muted); }
  .choice .error { grid-column:2; }
  .error { margin:0; color:var(--danger); font-size: var(--ui-font-control); }
  button { font:inherit; font-size: var(--ui-font-control); height:28px; box-sizing:border-box; padding:0 12px; border-radius:4px; border:1px solid var(--border); background:var(--surface-hover); color:var(--text); cursor:pointer; }
  button:hover:not(:disabled) { border-color:var(--accent); }
  button:focus-visible { outline:2px solid var(--accent); outline-offset:2px; }
  button:disabled { opacity:.55; cursor:default; }
  button.primary { color:var(--accent-contrast); background:var(--accent); border-color:var(--accent); }
  button.ghost,button.close { background:transparent; }
  button.close { border:0; font-size:16px; line-height:1; width:28px; padding:0; }
</style>
