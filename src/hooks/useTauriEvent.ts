import { useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";

/** Écoute un événement envoyé par le backend Rust. */
export function useTauriEvent(name: string, handler: () => void) {
  const ref = useRef(handler);

  useEffect(() => {
    ref.current = handler;
  });

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let cancelled = false;
    listen(name, () => ref.current()).then((fn) => {
      if (cancelled) fn();
      else unlisten = fn;
    });
    return () => {
      cancelled = true;
      if (unlisten) unlisten();
    };
  }, [name]);
}
