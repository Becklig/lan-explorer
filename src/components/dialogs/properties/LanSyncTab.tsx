import { useState } from "react";
import { api } from "../../../lib/tauri";
import type { Properties } from "../../../types";

export function LanSyncTab({ p, onChanged }: { p: Properties; onChanged: () => void }) {
  const [error, setError] = useState<string | null>(null);

  const toggle = async () => {
    try {
      if (p.lockedBy) await api.unlock(p.path);
      else await api.lock(p.path);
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
        <dd className="muted">Disponible avec le cache LRU (phase 2)</dd>
      </dl>
      {!p.isDir && (
        <button type="button" className="btn" onClick={() => void toggle()}>
          {p.lockedBy ? "Déverrouiller" : "Verrouiller pour édition"}
        </button>
      )}
      {error && <p className="error-text">{error}</p>}
    </div>
  );
}
