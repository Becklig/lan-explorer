import { useCallback, useEffect, useState } from "react";
import { api } from "../../../lib/tauri";
import { formatDate, formatSize } from "../../../lib/format";
import { useTauriEvent } from "../../../hooks/useTauriEvent";
import type { BackupStatus } from "../../../types";

type Props = { path: string; session: string | null; isDir: boolean };

export function BackupTab({ path, session, isDir }: Props) {
  const [status, setStatus] = useState<BackupStatus | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const load = useCallback(() => {
    api.backupStatus(session, path).then(setStatus).catch((e) => setError(String(e)));
  }, [session, path]);

  useEffect(() => {
    load();
  }, [load]);
  useTauriEvent("backup-finished", load);

  const local = session === null;

  const backupThisFolder = async () => {
    if (session === null) return;
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const job = await api.createBackup(session, path, null);
      await api.runBackup(job.id);
      setMessage("Sauvegarde terminée.");
      load();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const restore = async (snapshotId: string) => {
    if (!status || !status.jobId) return;
    setError(null);
    try {
      const dest = await api.restoreSnapshot(status.jobId, snapshotId, status.relPath);
      setMessage(`Version restaurée dans : ${dest}`);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <div>
      <dl className="props">
        <dt>Statut :</dt>
        <dd>{status?.covered ? "Sauvegardé" : "Non sauvegardé"}</dd>
        <dt>Backup :</dt>
        <dd>{status?.jobName ?? "—"}</dd>
        <dt>Dernier snapshot :</dt>
        <dd>{status?.lastRun ? formatDate(status.lastRun) : "—"}</dd>
      </dl>

      {status && !status.covered && !local && isDir && (
        <button type="button" className="btn primary" disabled={busy} onClick={() => void backupThisFolder()}>
          Sauvegarder ce dossier (Parachute)
        </button>
      )}
      {status && !status.covered && !local && !isDir && (
        <p className="muted">
          Ce fichier n'est dans aucun backup. Sauvegardez son dossier depuis le bouton « Backup » de la barre du
          haut.
        </p>
      )}
      {status && !status.covered && local && (
        <p className="muted">
          Non sauvegardé dans un coffre-fort. Pour le protéger chez un hôte (chiffré, illisible pour lui), utilisez
          le bouton « Backup » de la barre du haut.
        </p>
      )}

      {status && status.covered && !status.connected && (
        <p className="muted">
          Connectez-vous à l'hôte de votre coffre-fort pour voir et restaurer les versions de cet élément.
        </p>
      )}

      {status && status.covered && status.connected && (
        <>
          <p className="list-title">Versions disponibles</p>
          <ul className="version-list">
            {status.versions.length === 0 && (
              <li className="muted">Cet élément n'existe dans aucun snapshot.</li>
            )}
            {status.versions.map((v) => (
              <li key={v.snapshotId} className="version-row">
                <div className="backup-title">
                  <strong>{formatDate(v.created)}</strong>
                  <small>{v.isDir ? "Dossier" : formatSize(v.size)}</small>
                </div>
                <button type="button" className="btn" onClick={() => void restore(v.snapshotId)}>
                  Restaurer cette version
                </button>
              </li>
            ))}
          </ul>
        </>
      )}

      {message && <p className="notice-ok">{message}</p>}
      {error && <p className="error-text">{error}</p>}
    </div>
  );
}
