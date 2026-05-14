import { invoke } from "@tauri-apps/api/core";

export function access() {
  async function storeMovements() {
    try {
      const response = await invoke("store_movements");

      return response;
    } catch (e) {
      console.log("An error occurred", e);
      throw e;
    }
  }

  return { storeMovements };
}