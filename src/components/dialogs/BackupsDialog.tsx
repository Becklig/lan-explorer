import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import { formatDate, formatSize } from "../../lib/format";
import { useTauriEvent } from "../../hooks/useTauriEvent";
import type {
  BackupFinished,
  BackupJobInfo,
  BackupProgress,
  RemoteSummary,
  SnapshotSummary,
  VaultInfo,
} from "../../types";
import { Modal } from "../common/Modal";

type Props = {
  session: string | null;
  sessionName: string | null;
  sessions: RemoteSummary[];
  path: string;
  onClose: () => void;
};

type VaultTarget = { session: RemoteSummary; info: VaultInfo };

export function BackupsDialog({ session, sessionName, sessions, path, onClose }: Props) {
  const [jobs, setJobs] = useState<BackupJobInfo[]>([]);
  const [progress, setProgress] = useState<Record<string, BackupProgress>>({});
  const [openJob, setOpenJob] = useState<string | null>(null);
  const [snaps, setSnaps] = useState<SnapshotSummary[]>([]);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [targets, setTargets] = useState<VaultTarget[]>([]);
  const [target, setTarget] = useState<string | null>(null);

  const loadJobs = useCallback(() => {
    api.listBackups().then(setJobs).catch(() => setJobs([]));
  }, []);

  const loadSnaps = useCallback((jobId: string) => {
    setError(null);
    api
      .listSnapshots(jobId)
      .then(setSnaps)
      .catch((e) => {
        setSnaps([]);
        setError(String(e));
      });
  }, []);

  useEffect(() => {
    loadJobs();
  }, [loadJobs]);

  // Sur le disque local : quels hôtes connectés acceptent mon Coffre-fort ?
  useEffect(() => {
    if (session !== null) return;
    let cancelled = false;
    Promise.all(
      sessions.map((s) =>
        api
          .vaultInfo(s.id)
          .then((info): VaultTarget => ({ session: s, info }))
          .catch(() => null),
      ),
    ).then((list) => {
      if (!cancelled) setTargets(list.filter((x): x is VaultTarget => x !== null));
    });
    return () => {
      cancelled = true;
    };
  }, [session, sessions]);

  useTauriEvent<BackupProgress>("backup-progress", (p) =>
    setProgress((prev) => ({ ...prev, [p.jobId]: p })),
  );
  useTauriEvent<BackupFinished>("backup-finished", (f) => {
    setProgress((prev) => {
      const next = { ...prev };
      delete next[f.jobId];
      return next;
    });
    loadJobs();
    if (openJob === f.jobId) loadSnaps(f.jobId);
  });

  const run = async (jobId: string) => {
    setError(null);
    setMessage(null);
    try {
      const r = await api.runBackup(jobId);
      const skipped = r.skipped > 0 ? `, ${r.skipped} fichier(s) illisible(s) ignoré(s)` : "";
      setMessage(
        `Sauvegarde terminée : ${r.files} fichier(s), ${formatSize(r.bytes)} au total, ${formatSize(r.newBytes)} ajoutés${skipped}.`,
      );
    } catch (e) {
      setError(String(e));
    }
    loadJobs();
  };

  const createParachute = async () => {
    if (session === null) return;
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const job = await api.createBackup(session, path, null);
      loadJobs();
      await run(job.id);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const allowed = targets.filter((t) => t.info.allowed);
  const chosen = target ?? (allowed.length > 0 ? allowed[0].session.id : null);

  const createVault = async () => {
    if (chosen === null) return;
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const job = await api.createVaultBackup(chosen, path, null);
      loadJobs();
      await run(job.id);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const toggleVersions = (jobId: string) => {
    if (openJob === jobId) {
      setOpenJob(null);
      return;
    }
    setOpenJob(jobId);
    setSnaps([]);
    loadSnaps(jobId);
  };

  const restore = async (jobId: string, snapshotId: string) => {
    setError(null);
    try {
      const dest = await api.restoreSnapshot(jobId, snapshotId, null);
      setMessage(`Version restaurée dans : ${dest}`);
    } catch (e) {
      setError(String(e));
    }
  };

  const removeSnapshot = async (jobId: string, snapshotId: string) => {
    setError(null);
    try {
      await api.deleteSnapshot(jobId, snapshotId);
      loadSnaps(jobId);
    } catch (e) {
      setError(String(e));
    }
  };

  const removeJob = async (jobId: string) => {
    setError(null);
    try {
      await api.deleteBackup(jobId);
      setConfirmDelete(null);
      if (openJob === jobId) setOpenJob(null);
      loadJobs();
    } catch (e) {
      setError(String(e));
    }
  };

  const here = path === "" ? "toute la racine" : `« ${path} »`;

  return (
    <Modal
      title="Mes Backups"
      subtitle="Parachute : copie sur ce PC · Coffre-fort : copie chiffrée chez un hôte"
      width={720}
      onClose={onClose}
      footer={
        <>
          <span className="grow" />
          <button type="button" className="btn primary" onClick={onClose}>
            Fermer
          </button>
        </>
      }
    >
      {session !== null ? (
        <div className="backup-new">
          <button type="button" className="btn primary" disabled={busy} onClick={() => void createParachute()}>
            Parachute : sauvegarder {here} de {sessionName ?? "l'hôte"} sur ce PC
          </button>
          <p className="muted">
            Copie chiffrée et versionnée de ce dossier, conservée sur ce PC même si l'hôte s'éteint.
          </p>
        </div>
      ) : (
        <div className="backup-new">
          {allowed.length > 0 ? (
            <>
              <div className="vault-row">
                <select
                  className="vault-select"
                  value={chosen ?? ""}
                  onChange={(e) => setTarget(e.target.value)}
                  aria-label="Hôte de destination"
                >
                  {allowed.map((t) => (
                    <option key={t.session.id} value={t.session.id}>
                      {t.session.name} ({formatSize(t.info.used)} / {formatSize(t.info.quota)})
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  className="btn primary"
                  disabled={busy || chosen === null || path === ""}
                  onClick={() => void createVault()}
                >
                  Coffre-fort : sauvegarder {here} chez cet hôte
                </button>
              </div>
              <p className="muted">
                {path === ""
                  ? "Ouvrez d'abord le dossier à sauvegarder dans le Disque Hôte (votre disque local)."
                  : "Envoyé chiffré avec votre clé personnelle : l'hôte ne peut pas lire le contenu."}
              </p>
            </>
          ) : (
            <p className="muted">
              Parachute : connectez-vous au disque d'un hôte, ouvrez un dossier, puis « Backup ». Coffre-fort :
              il faut être connecté à un hôte qui l'autorise (option « Coffre-fort » de son invitation), puis
              ouvrir un de vos dossiers locaux.
            </p>
          )}
        </div>
      )}

      {message && <p className="notice-ok">{message}</p>}
      {error && <p className="error-text">{error}</p>}

      <ul className="backup-list">
        {jobs.length === 0 && <li className="muted">Aucun backup configuré.</li>}
        {jobs.map((job) => {
          const p = progress[job.id];
          const vault = job.kind === "vault";
          return (
            <li key={job.id} className="backup-job">
              <div className="backup-head">
                <div className="backup-title">
                  <strong>
                    {job.name} <span className="badge">{vault ? "Coffre-fort" : "Parachute"}</span>
                  </strong>
                  <small>
                    {job.source === "" ? "Racine" : job.source} · dernière sauvegarde{" "}
                    {job.lastRun ? formatDate(job.lastRun) : "jamais"} ·{" "}
                    {job.connected ? "hôte connecté" : "hôte non connecté"}
                  </small>
                  {job.lastError && <small className="error-text">Dernière erreur : {job.lastError}</small>}
                </div>
                <div className="backup-actions">
                  <button
                    type="button"
                    className="btn"
                    disabled={!job.connected || job.running || p !== undefined}
                    title={job.connected ? "Créer un nouveau snapshot" : "Connectez-vous d'abord à l'hôte"}
                    onClick={() => void run(job.id)}
                  >
                    Sauvegarder maintenant
                  </button>
                  <button
                    type="button"
                    className="btn"
                    disabled={vault && !job.connected}
                    title={vault && !job.connected ? "Connectez-vous à l'hôte pour accéder à votre coffre-fort" : ""}
                    onClick={() => toggleVersions(job.id)}
                  >
                    Versions
                  </button>
                  {!vault && (
                    <button
                      type="button"
                      className="btn"
                      title="Ouvre le dossier des données chiffrées"
                      onClick={() => {
                        void api
                          .openBackupFolder(job.id)
                          .then((p) => setMessage(`Données chiffrées : ${p}`))
                          .catch((e) => setError(String(e)));
                      }}
                    >
                      Emplacement
                    </button>
                  )}
                  {confirmDelete === job.id ? (
                    <button type="button" className="btn" onClick={() => void removeJob(job.id)}>
                      Confirmer : tout supprimer
                    </button>
                  ) : (
                    <button type="button" className="btn" onClick={() => setConfirmDelete(job.id)}>
                      Supprimer
                    </button>
                  )}
                </div>
              </div>

              {p && (
                <div className="backup-progress">
                  <progress value={p.doneBytes} max={Math.max(p.totalBytes, 1)} />
                  <small>
                    {p.phase === "scan" ? "Analyse du dossier…" : `${p.doneFiles}/${p.totalFiles} fichiers`}
                    {p.current ? ` · ${p.current}` : ""}
                  </small>
                </div>
              )}

              {openJob === job.id && (
                <ul className="version-list">
                  {snaps.length === 0 && <li className="muted">Aucune version.</li>}
                  {snaps.map((s) => (
                    <li key={s.id} className="version-row">
                      <div className="backup-title">
                        <strong>{formatDate(s.created)}</strong>
                        <small>
                          {s.files} fichier(s) · {formatSize(s.bytes)} · {formatSize(s.newBytes)} nouveaux
                        </small>
                      </div>
                      <div className="backup-actions">
                        <button type="button" className="btn" onClick={() => void restore(job.id, s.id)}>
                          Restaurer
                        </button>
                        <button type="button" className="btn" onClick={() => void removeSnapshot(job.id, s.id)}>
                          Supprimer
                        </button>
                      </div>
                    </li>
                  ))}
                </ul>
              )}
            </li>
          );
        })}
      </ul>
    </Modal>
  );
}
