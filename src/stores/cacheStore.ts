import { api } from "../lib/tauri";

const KEY = "lan-explorer:cache-mb";

export const CACHE_LIMITS_MB = [256, 512, 1024, 2048, 5120];

/** Limite choisie par l'utilisateur lors d'une session précédente. */
export function savedCacheLimit(): number | null {
  try {
    const value = Number(localStorage.getItem(KEY));
    return value > 0 ? value : null;
  } catch {
    return null;
  }
}

export async function saveCacheLimit(megabytes: number): Promise<void> {
  try {
    localStorage.setItem(KEY, String(megabytes));
  } catch {
    /* stockage indisponible : la limite ne sera pas mémorisée */
  }
  await api.setCacheLimit(megabytes);
}
