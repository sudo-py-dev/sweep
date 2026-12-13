<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { InstalledApp, Inventory, SourceId } from "./lib/types";
  import { loadInventory } from "./lib/api";

  let inventory: Inventory | null = null;
  let sampleMode = false;
  let loadError: string | null = null;

  let query = "";
  let activeSources = new Set<SourceId>();
  let sortKey: "name" | "size" | "source" = "name";
  let sortAsc = true;
  let selected = 0;
  let searchEl: HTMLInputElement;
  let listEl: HTMLDivElement;

  const SOURCE_META: Record<SourceId, { label: string; color: string }> = {
    apt: { label: "APT", color: "#ff7b72" },
    flatpak: { label: "FLATPAK", color: "#79c0ff" },
    snap: { label: "SNAP", color: "#7ee787" },
    appimage: { label: "APPIMAGE", color: "#d2a8ff" },
  };

  onMount(async () => {
    try {
      const result = await loadInventory();
      inventory = result.inventory;
      sampleMode = result.sample;
      activeSources = new Set(
        result.inventory.sources.filter((s) => s.available).map((s) => s.id)
      );
    } catch (e) {
      loadError = e instanceof Error ? e.message : String(e);
    }
  });

  function toggleSource(id: SourceId) {
    const next = new Set(activeSources);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    activeSources = next;
    selected = 0;
  }

  function setSort(key: typeof sortKey) {
    if (sortKey === key) sortAsc = !sortAsc;
    else {
      sortKey = key;
      sortAsc = key === "name";
    }
    selected = 0;
  }

  function fmtSize(bytes: number | null): string {
    if (bytes == null) return "—";
    if (bytes >= 1 << 30) return (bytes / (1 << 30)).toFixed(1) + " GiB";
    if (bytes >= 1 << 20) return (bytes / (1 << 20)).toFixed(1) + " MiB";
    if (bytes >= 1 << 10) return Math.round(bytes / (1 << 10)) + " KiB";
    return bytes + " B";
  }

  async function onKeydown(e: KeyboardEvent) {
    if (e.altKey || e.metaKey || e.ctrlKey || e.isComposing) return;
    if (e.key === "/" && document.activeElement !== searchEl) {
      e.preventDefault();
      searchEl?.focus();
      return;
    }
    if (e.key === "Escape") {
      searchEl?.blur();
      query = "";
      return;
    }
    if (!filtered.length || !["ArrowUp", "ArrowDown"].includes(e.key)) return;
    if (e.key === "ArrowDown") {
      e.preventDefault();
      selected = Math.min(filtered.length - 1, selected + 1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      selected = Math.max(0, selected - 1);
    }
    await tick();
    const row = listEl?.querySelector<HTMLElement>(".sel");
    if (listEl?.contains(document.activeElement)) row?.focus({ preventScroll: true });
    row?.scrollIntoView({ block: "nearest" });
  }

  $: filtered = (inventory?.apps ?? [])
    .filter((a) => activeSources.has(a.source))
    .filter((a) => a.name.toLowerCase().includes(query.trim().toLowerCase()))
    .sort((a, b) => {
      let cmp = 0;
      if (sortKey === "name") cmp = a.name.localeCompare(b.name);
      else if (sortKey === "size") cmp = (a.size_bytes ?? -1) - (b.size_bytes ?? -1);
      else cmp = a.source.localeCompare(b.source);
      return sortAsc ? cmp : -cmp;
    });

  $: if (selected >= filtered.length) selected = Math.max(0, filtered.length - 1);
  $: selectedApp = (filtered[selected] ?? null) as InstalledApp | null;
  $: totalBytes = filtered.reduce((sum, a) => sum + (a.size_bytes ?? 0), 0);
</script>

<svelte:window on:keydown={onKeydown} />

<main>
  <header>
    <div class="brand">
      <span class="prompt">&gt;</span> sweep <span class="dim">/ linux app manager</span>
    </div>
    <div class="header-meta">
      {#if inventory}
        <span class="dim">scanned {new Date(inventory.scanned_at).toLocaleTimeString()}</span>
      {/if}
      <span class="badge readonly">READ-ONLY MILESTONE</span>
    </div>
  </header>

  {#if sampleMode}
    <div class="banner sample">PREVIEW: SAMPLE DATA, not a real scan. Run inside Tauri on Linux for the live inventory.</div>
  {/if}
  {#if loadError}
    <div class="banner error">Inventory failed: {loadError}</div>
  {/if}

  <div class="toolbar">
    <div class="search">
      <span class="prompt">/</span>
      <input
        bind:this={searchEl}
        bind:value={query}
        placeholder="search apps…  (press / to focus, Esc to clear)"
        aria-label="Search installed software"
        spellcheck="false"
      />
    </div>
    <div class="filters">
      {#each (inventory?.sources ?? []).filter((source) => source.available) as s}
        <button
          class="chip"
          class:off={!activeSources.has(s.id)}
          style="--src: {SOURCE_META[s.id].color}"
          title={s.available ? (s.error ?? s.display_name) : s.display_name + " not present on this machine"}
          aria-pressed={activeSources.has(s.id)}
          on:click={() => toggleSource(s.id)}
        >
          {SOURCE_META[s.id].label}
          <span class="count">{inventory?.apps.filter((a) => a.source === s.id).length ?? 0}</span>
        </button>
      {/each}
    </div>
  </div>

  {#each (inventory?.sources ?? []).filter((source) => source.error) as source}
    <div class="banner error" role="status">{source.display_name} could not be listed: {source.error}</div>
  {/each}

  <div class="listhead">
    <button class="col name" on:click={() => setSort("name")}>NAME {sortKey === "name" ? (sortAsc ? "▲" : "▼") : ""}</button>
    <span class="col version">VERSION</span>
    <button class="col source" on:click={() => setSort("source")}>SOURCE {sortKey === "source" ? (sortAsc ? "▲" : "▼") : ""}</button>
    <button class="col size" on:click={() => setSort("size")}>SIZE {sortKey === "size" ? (sortAsc ? "▲" : "▼") : ""}</button>
    <span class="col date">INSTALLED</span>
  </div>

  <div class="list" bind:this={listEl} role="listbox" aria-label="Installed software">
    {#each filtered as app, i (app.id)}
      <button
        class="row"
        class:sel={i === selected}
        role="option"
        aria-selected={i === selected}
        tabindex={i === selected ? 0 : -1}
        on:click={() => (selected = i)}
      >
        <span class="col name">
          {app.name}
          {#if app.protected}<span class="tag protected" title="Known system component">protected</span>{/if}
          {#if app.heuristic}<span class="tag heuristic" title="Best-effort detection; AppImages have no registry">heuristic</span>{/if}
        </span>
        <span class="col version dim">{app.version ?? "—"}</span>
        <span class="col source">
          <span class="src" style="--src: {SOURCE_META[app.source].color}">{SOURCE_META[app.source].label}</span>
        </span>
        <span class="col size">{fmtSize(app.size_bytes)}</span>
        <span class="col date dim">{app.installed_at ?? "—"}</span>
      </button>
    {:else}
      <div class="empty dim">{loadError ? "Inventory unavailable" : inventory ? "No entries match" : "Loading…"}</div>
    {/each}
  </div>

  {#if selectedApp}
    <section class="detail">
      <div class="detail-grid">
        <div><span class="dim">id</span> {selectedApp.id}</div>
        <div><span class="dim">source</span> {inventory?.sources.find((s) => s.id === selectedApp.source)?.display_name}{selectedApp.scope ? ` (${selectedApp.scope})` : ""}</div>
        <div><span class="dim">size</span> {fmtSize(selectedApp.size_bytes)}</div>
        <div><span class="dim">installed</span> {selectedApp.installed_at ?? "unknown"}</div>
      </div>
      <div class="actions">
        <button class="action" disabled title="Milestone 2: will show an exact removal preview and require confirmation">uninstall</button>
        <button class="action" disabled title="Milestone 3: dry-run leftover scan, Trash-only deletes">clean leftovers</button>
        <span class="dim note">removal ships in milestone 2 with preview + confirm</span>
      </div>
    </section>
  {/if}

  <footer>
    <span>{filtered.length} entries · {fmtSize(totalBytes)} known size</span>
    <span class="dim">↑/↓ select · / search · click headers to sort</span>
  </footer>
</main>
