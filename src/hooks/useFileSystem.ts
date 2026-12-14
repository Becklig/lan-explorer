import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/tauri";
import type { FileEntry } from "../types";

/** Dossier courant, historique précédent/suivant et contenu (local ou d'une session distante). */
export function useFileSystem(session: string | null) {
  const [history, setHistory] = useState<string[]>([""]);
  const [index, setIndex] = useState(0);
  const [entries, setEntries] = useState<FileEntry[]>([]);
  const [error, setError] = useState<string | null>(null);
  const path = history[index];

  const refresh = useCallback(() => {
    api
      .listDir(path, session)
      .then((list) => {
        // On ne remplace la liste que si elle a changé (évite des rendus inutiles).
        setEntries((prev) => (JSON.stringify(prev) === JSON.stringify(list) ? prev : list));
        setError(null);
      })
      .catch((e) => {
        setEntries([]);
        setError(String(e));
      });
  }, [path, session]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  // Rafraîchissement automatique : toutes les 5 s et au retour sur la fenêtre.
  useEffect(() => {
    const tick = () => {
      if (document.visibilityState === "visible") refresh();
    };
    const id = window.setInterval(tick, 5000);
    window.addEventListener("focus", tick);
    return () => {
      window.clearInterval(id);
      window.removeEventListener("focus", tick);
    };
  }, [refresh]);

  const navigate = useCallback(
    (target: string) => {
      if (target === path) return;
      setHistory((h) => [...h.slice(0, index + 1), target]);
      setIndex((i) => i + 1);
    },
    [path, index],
  );

  const back = useCallback(() => setIndex((i) => Math.max(0, i - 1)), []);
  const forward = useCallback(
    () => setIndex((i) => Math.min(history.length - 1, i + 1)),
    [history.length],
  );

  return {
    path,
    entries,
    error,
    refresh,
    navigate,
    back,
    forward,
    canBack: index > 0,
    canForward: index < history.length - 1,
  };
}
