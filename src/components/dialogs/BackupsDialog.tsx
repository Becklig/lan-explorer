import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import { formatDate, formatSize } from "../../lib/format";
import { useTauriEvent } from "../../hooks/useTauriEvent";
import type { BackupFinished, BackupJobInfo, BackupProgress, SnapshotSummary } from "../../types";
import { Modal } from "../common/Modal";

type Props = {
  session: string | null;
  sessionName: string | null;
  path: string;
  onClose: () => void;
};

export function BackupsDialog({ session, sessionName, path, onClose }: Props) {
  const [jobs, setJobs] = useState<BackupJobInfo[]>([]);
  const [progress, setProgress] = useState<Record<string, BackupProgress>>({});
  const [openJob, setOpenJob] = useState<string | null>(null);
  const [snaps, setSnaps] = useState<SnapshotSummary[]>([]);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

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

  const createHere = async () => {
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
      subtitle="Copie chiffrée et versionnée, conservée sur ce PC"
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
          <button type="button" className="btn primary" disabled={busy} onClick={() => void createHere()}>
            Sauvegarder {here} de {sessionName ?? "l'hôte"} sur ce PC
          </button>
          <p className="muted">
            Copie chiffrée et versionnée de ce dossier, conservée sur ce PC même si l'hôte s'éteint. Les fichiers
            cachés ne sont pas inclus.
          </p>
        </div>
      ) : (
        <p className="muted">
          Pour créer un backup, connectez-vous au disque d'un hôte (Sessions actives), ouvrez le dossier à
          protéger, puis cliquez sur « Backup ».
        </p>
      )}

      {message && <p className="notice-ok">{message}</p>}
      {error && <p className="error-text">{error}</p>}

      <ul className="backup-list">
        {jobs.length === 0 && <li className="muted">Aucun backup configuré.</li>}
        {jobs.map((job) => {
          const p = progress[job.id];
          return (
            <li key={job.id} className="backup-job">
              <div className="backup-head">
                <div className="backup-title">
                  <strong>{job.name}</strong>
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
                  <button type="button" className="btn" onClick={() => toggleVersions(job.id)}>
                    Versions
                  </button>
                  <button
                    type="button"
                    className="btn"
                    title="Ouvre le dossier des données chiffrées"
                    onClick={() => {
                      void api
                        .openBackupFolder(job.id)
                        .then((p2) => setMessage(`Données chiffrées : ${p2}`))
                        .catch((e) => setError(String(e)));
                    }}
                  >
                    Emplacement
                  </button>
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
