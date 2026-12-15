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
  created: number;
  lastSeen: number;
};
