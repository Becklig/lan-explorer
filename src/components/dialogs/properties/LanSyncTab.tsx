import { useState } from "react";
import { api } from "../../../lib/tauri";
import type { Properties } from "../../../types";

type Props = {
  p: Properties;
  session: string | null;
  canWrite: boolean;
  onChanged: () => void;
};

export function LanSyncTab({ p, session, canWrite, onChanged }: Props) {
  const [error, setError] = useState<string | null>(null);

  const toggle = async () => {
    try {
      if (p.lockedBy) await api.unlock(p.path, session);
      else await api.lock(p.path, session);
      setError(null);
      onChanged();
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <div>
      <dl className="props">
        <dt>Verrouillage :</dt>
        <dd>{p.lockedBy ? `En cours d'édition par ${p.lockedBy}` : "Libre"}</dd>
        <dt>Cache local :</dt>
        <dd className="muted">Disponible avec le cache LRU (prochaine étape)</dd>
      </dl>
      {!p.isDir && canWrite && (
        <button type="button" className="btn" onClick={() => void toggle()}>
          {p.lockedBy ? "Déverrouiller" : "Verrouiller pour édition"}
        </button>
      )}
      {!p.isDir && !canWrite && <p className="muted">Accès en lecture seule : verrouillage indisponible.</p>}
      {error && <p className="error-text">{error}</p>}
    </div>
  );
}
