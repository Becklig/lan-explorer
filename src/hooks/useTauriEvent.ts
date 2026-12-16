import { useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";

/** Écoute un événement envoyé par le backend Rust. */
export function useTauriEvent<T = unknown>(name: string, handler: (payload: T) => void) {
  const ref = useRef(handler);

  useEffect(() => {
    ref.current = handler;
  });

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let cancelled = false;
    listen<T>(name, (event) => ref.current(event.payload)).then((fn) => {
      if (cancelled) fn();
      else unlisten = fn;
    });
    return () => {
      cancelled = true;
      if (unlisten) unlisten();
    };
  }, [name]);
}
