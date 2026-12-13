import type { Inventory } from "./types";
import { sampleInventory } from "./sampleData";

const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export interface InventoryResult {
  inventory: Inventory;
  /** True when rendering built-in sample data (browser/dev preview). */
  sample: boolean;
}

/**
 * Loads the installed-app inventory.
 * Inside Tauri this calls the Rust `inventory` command; in a plain browser
 * (dev preview) it returns clearly-labeled sample data so the UI can be
 * exercised without a backend.
 */
export async function loadInventory(): Promise<InventoryResult> {
  if (isTauri) {
    const { invoke } = await import("@tauri-apps/api/core");
    const inventory = await invoke<Inventory>("inventory");
    return { inventory, sample: false };
  }
  return { inventory: sampleInventory(), sample: true };
}
