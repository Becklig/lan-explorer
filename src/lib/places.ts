import type { Place } from "../types";

/** Chemin de la page « Ce PC ». */
export const THIS_PC = "@";

export type Crumb = { label: string; path: string };

/** Fil d'Ariane d'un chemin : dans le partage, ou à travers un disque (« @c/… »). */
export function buildCrumbs(path: string, places: Place[], rootLabel: string, pcLabel: string): Crumb[] {
  if (path === THIS_PC) return [{ label: pcLabel, path: THIS_PC }];
  const parts = path === "" ? [] : path.split("/");
  const upTo = (i: number) => parts.slice(0, i + 1).join("/");
  if (path.startsWith("@")) {
    const drive = places.find((p) => p.kind === "drive" && p.path === parts[0]);
    return [
      { label: pcLabel, path: THIS_PC },
      { label: drive ? drive.name : parts[0].slice(1).toUpperCase(), path: parts[0] },
      ...parts.slice(1).map((label, i) => ({ label, path: upTo(i + 1) })),
    ];
  }
  return [{ label: rootLabel, path: "" }, ...parts.map((label, i) => ({ label, path: upTo(i) }))];
}
