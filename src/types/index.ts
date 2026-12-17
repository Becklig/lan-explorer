export type FileEntry = {
  name: string;
  path: string;
  isDir: boolean;
  size: number;
  modified: number | null;
  kind: string;
  hidden: boolean;
  lockedBy: string | null;
};

export type Properties = {
  name: string;
  path: string;
  kind: string;
  isDir: boolean;
  size: number;
  created: number | null;
  modified: number | null;
  readonly: boolean;
  hidden: boolean;
  lockedBy: string | null;
  cached: boolean;
};

/** Hôte détecté sur le réseau local. */
export type SessionInfo = {
  id: string;
  name: string;
  address: string;
  state: string;
  sessionId: string | null;
};

/** Connexion active vers le disque d'un hôte. */
export type RemoteSummary = {
  id: string;
  name: string;
  address: string;
  write: boolean;
};

export type InvitationInfo = {
  pin: string;
  address: string;
  qrSvg: string | null;
  expiresInSecs: number;
};

/** Invité connecté à mon disque. */
export type GuestInfo = {
  id: string;
  name: string;
  scope: string;
  write: boolean;
  address: string;
};

export type ViewMode = "grid" | "list";

export type OpenResult = { fromCache: boolean };

export type CacheInfo = { size: number; limit: number };

/** Hôte mémorisé : reconnexion possible sans PIN. */
export type KnownInfo = {
  hostId: string;
  hostName: string;
  address: string;
  online: boolean;
  connectedId: string | null;
};

/** Appareil autorisé à se reconnecter à mon disque. */
export type TrustedInfo = {
  deviceId: string;
  name: string;
  scope: string;
  write: boolean;
  vault: boolean;
  quota: number;
  created: number;
  lastSeen: number;
};

export type BackupJobInfo = {
  id: string;
  kind: string;
  name: string;
  hostId: string;
  hostName: string;
  source: string;
  keep: number;
  created: number;
  lastRun: number | null;
  lastError: string | null;
  connected: boolean;
  running: boolean;
};

export type SnapshotSummary = {
  id: string;
  created: number;
  label: string;
  source: string;
  files: number;
  bytes: number;
  newBytes: number;
};

export type BackupRunResult = {
  snapshotId: string;
  files: number;
  bytes: number;
  newBytes: number;
  skipped: number;
};

export type BackupProgress = {
  jobId: string;
  phase: string;
  doneFiles: number;
  totalFiles: number;
  doneBytes: number;
  totalBytes: number;
  current: string;
};

export type BackupFinished = { jobId: string; ok: boolean; message: string };

export type FileVersion = {
  snapshotId: string;
  created: number;
  size: number;
  modified: number | null;
  isDir: boolean;
};

export type BackupStatus = {
  covered: boolean;
  jobId: string | null;
  jobName: string | null;
  lastRun: number | null;
  connected: boolean;
  relPath: string;
  versions: FileVersion[];
};

/** Capacité d'un hôte à stocker mon Coffre-fort. */
export type VaultInfo = {
  allowed: boolean;
  used: number;
  quota: number;
  message: string | null;
};

export type SettingsInfo = {
  root: string;
  savedRoot: string | null;
  defaultRoot: string;
  hostName: string;
  savedHostName: string | null;
  restartNeeded: boolean;
  dataDir: string;
  port: number;
};

export type FolderItem = { name: string; path: string };

export type FolderListing = { path: string; parent: string | null; dirs: FolderItem[] };

export type TransferProgress = { name: string; kind: string; done: number; total: number };
