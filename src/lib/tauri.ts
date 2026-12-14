import { invoke } from "@tauri-apps/api/core";
import type {
  CacheInfo,
  FileEntry,
  GuestInfo,
  InvitationInfo,
  OpenResult,
  Properties,
  RemoteSummary,
  SessionInfo,
} from "../types";

/** `session` = identifiant d'une connexion distante, null pour le disque local. */
export const api = {
  getRoot: () => invoke<string>("get_root"),
  listDir: (path: string, session: string | null = null) =>
    invoke<FileEntry[]>("list_dir", { path, session }),
  properties: (path: string, session: string | null = null) =>
    invoke<Properties>("file_properties", { path, session }),
  lock: (path: string, session: string | null = null) =>
    invoke<void>("lock_file", { path, session }),
  unlock: (path: string, session: string | null = null) =>
    invoke<void>("unlock_file", { path, session }),

  openFile: (path: string, session: string | null, edit: boolean) =>
    invoke<OpenResult>("open_file", { path, session, edit }),
  sendChanges: (path: string, session: string | null) =>
    invoke<void>("send_changes", { path, session }),
  cacheInfo: () => invoke<CacheInfo>("cache_info"),
  setCacheLimit: (megabytes: number) => invoke<void>("set_cache_limit", { megabytes }),
  clearCache: () => invoke<void>("clear_cache"),

  discoverSessions: () => invoke<SessionInfo[]>("discover_sessions"),
  joinSession: (address: string, pin: string) =>
    invoke<RemoteSummary>("join_session", { address, pin }),
  listConnected: () => invoke<RemoteSummary[]>("list_connected"),
  leaveSession: (id: string) => invoke<void>("leave_session", { id }),

  createInvitation: (scope: string, write: boolean) =>
    invoke<InvitationInfo>("create_invitation", { scope, write }),
  cancelInvitation: () => invoke<void>("cancel_invitation"),
  listGuests: () => invoke<GuestInfo[]>("list_guests"),
};
