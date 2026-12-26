import { invoke } from "@tauri-apps/api/core";
import type {
  ActivityEvent,
  BackupJobInfo,
  BackupRunResult,
  BackupStatus,
  CacheInfo,
  FileEntry,
  FolderListing,
  GuestInfo,
  InvitationInfo,
  KnownInfo,
  OpenResult,
  PendingDelete,
  Place,
  Properties,
  RemoteSummary,
  SessionInfo,
  SettingsInfo,
  SnapshotSummary,
  TrustedInfo,
} from "../types";

/** `session` = identifiant d'une connexion distante, null pour le disque local. */
export const api = {
  getRoot: () => invoke<string>("get_root"),
  listPlaces: (session: string | null) => invoke<Place[]>("list_places", { session }),
  setDriveShared: (driveId: string, shared: boolean) =>
    invoke<void>("set_drive_shared", { driveId, shared }),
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

  createFolder: (parent: string, name: string, session: string | null) =>
    invoke<void>("create_folder", { parent, name, session }),
  createFile: (parent: string, name: string, session: string | null) =>
    invoke<void>("create_file", { parent, name, session }),
  deleteEntry: (path: string, session: string | null) =>
    invoke<void>("delete_entry", { path, session }),
  uploadFile: (localPath: string, parent: string, session: string) =>
    invoke<void>("upload_file", { localPath, parent, session }),
  openTrash: () => invoke<string>("open_trash"),
  listPendingDeletes: () => invoke<PendingDelete[]>("list_pending_deletes"),
  answerDelete: (requestId: string, allow: boolean) =>
    invoke<boolean>("answer_delete", { requestId, allow }),
  recentActivity: (limit: number) => invoke<ActivityEvent[]>("recent_activity", { limit }),

  discoverSessions: () => invoke<SessionInfo[]>("discover_sessions"),
  listKnown: () => invoke<KnownInfo[]>("list_known"),
  joinSession: (address: string, pin: string) =>
    invoke<RemoteSummary>("join_session", { address, pin }),
  connectKnown: (hostId: string, address: string | null) =>
    invoke<RemoteSummary>("connect_known", { hostId, address }),
  forgetHost: (hostId: string) => invoke<void>("forget_host", { hostId }),
  listConnected: () => invoke<RemoteSummary[]>("list_connected"),
  leaveSession: (id: string) => invoke<void>("leave_session", { id }),

  createInvitation: (scope: string, write: boolean, remember: boolean, deleteMode: string) =>
    invoke<InvitationInfo>("create_invitation", { scope, write, remember, deleteMode }),
  cancelInvitation: () => invoke<void>("cancel_invitation"),
  listGuests: () => invoke<GuestInfo[]>("list_guests"),
  kickGuest: (guestId: string) => invoke<void>("kick_guest", { guestId }),
  listTrusted: () => invoke<TrustedInfo[]>("list_trusted"),
  revokeDevice: (deviceId: string) => invoke<boolean>("revoke_device", { deviceId }),
  updateDevice: (deviceId: string, write: boolean, deleteMode: string, scope: string) =>
    invoke<void>("update_device", { deviceId, write, deleteMode, scope }),

  listBackups: () => invoke<BackupJobInfo[]>("list_backups"),
  createBackup: (session: string, path: string, keep: number | null) =>
    invoke<BackupJobInfo>("create_backup", { session, path, keep }),
  runBackup: (jobId: string) => invoke<BackupRunResult>("run_backup", { jobId }),
  deleteBackup: (jobId: string) => invoke<void>("delete_backup", { jobId }),
  listSnapshots: (jobId: string) => invoke<SnapshotSummary[]>("list_snapshots", { jobId }),
  restoreSnapshot: (jobId: string, snapshotId: string, only: string | null) =>
    invoke<string>("restore_snapshot", { jobId, snapshotId, only }),
  deleteSnapshot: (jobId: string, snapshotId: string) =>
    invoke<void>("delete_snapshot", { jobId, snapshotId }),
  backupStatus: (session: string | null, path: string) =>
    invoke<BackupStatus>("backup_status", { session, path }),
  openBackupFolder: (jobId: string) => invoke<string>("open_backup_folder", { jobId }),

  getSettings: () => invoke<SettingsInfo>("get_settings"),
  saveSettings: (root: string, hostName: string) =>
    invoke<SettingsInfo>("save_settings", { root, hostName }),
  browseFolders: (path: string | null, files = false) =>
    invoke<FolderListing>("browse_folders", { path, files }),
};
