import { invoke } from "@tauri-apps/api/core";
import type { FileEntry, Properties, SessionInfo } from "../types";

export const api = {
  getRoot: () => invoke<string>("get_root"),
  listDir: (path: string) => invoke<FileEntry[]>("list_dir", { path }),
  properties: (path: string) => invoke<Properties>("file_properties", { path }),
  lock: (path: string) => invoke<void>("lock_file", { path }),
  unlock: (path: string) => invoke<void>("unlock_file", { path }),
  discoverSessions: () => invoke<SessionInfo[]>("discover_sessions"),
  joinSession: (pin: string) => invoke<void>("join_session", { pin }),
};
