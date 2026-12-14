import { useCallback, useEffect, useState } from "react";
import { api } from "../../../lib/tauri";
import { formatSize } from "../../../lib/format";
import { CACHE_LIMITS_MB, saveCacheLimit } from "../../../stores/cacheStore";
import type { CacheInfo, Properties } from "../../../types";

function CachePanel() {
  const [info, setInfo] = useState<CacheInfo | null>(null);
  const [confirm, setConfirm] = useState(false);

  const load = useCallback(() => {
    api.cacheInfo().then(setInfo).catch(() => setInfo(null));
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  if (!info) return null;

  const limitMb = Math.round(info.limit / 1048576);
  const options = CACHE_LIMITS_MB.includes(limitMb)
    ? CACHE_LIMITS_MB
    : [...CACHE_LIMITS_MB, limitMb].sort((a, b) => a - b);

  return (
    <div className="cache-panel">
      <p>
        Cache des fichiers distants : <strong>{formatSize(info.size)}</strong> utilisés, limite{" "}
        <select
          value={limitMb}
          aria-label="Limite du cache"
          onChange={(e) => {
            void saveCacheLimit(Number(e.target.value)).then(load);
          }}
        >
          {options.map((mb) => (
            <option key={mb} value={mb}>
              {mb >= 1024 ? `${mb / 1024} Go` : `${mb} Mo`}
            </option>
          ))}
        </select>
      </p>
      {confirm ? (
        <p>
          <span className="error-text">Supprime aussi les modifications non envoyées. </span>
          <button
            type="button"
            className="btn"
            onClick={() => {
              api
                .clearCache()
                .then(() => {
                  setConfirm(false);
                  load();
                })
                .catch(() => setConfirm(false));
            }}
          >
            Confirmer
          </button>{" "}
          <button type="button" className="btn" onClick={() => setConfirm(false)}>
            Annuler
          </button>
        </p>
      ) : (
        <button type="button" className="btn" onClick={() => setConfirm(true)}>
          Vider le cache
        </button>
      )}
    </div>
  );
}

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

  const cacheText = p.isDir
    ? "—"
    : session === null
      ? "Fichier local : aucune copie nécessaire"
      : p.cached
        ? "Oui : copie à jour sur ce PC"
        : "Non : sera téléchargé à l'ouverture";

  return (
    <div>
      <dl className="props">
        <dt>Verrouillage :</dt>
        <dd>{p.lockedBy ? `En cours d'édition par ${p.lockedBy}` : "Libre"}</dd>
        <dt>Cache local :</dt>
        <dd>{cacheText}</dd>
      </dl>
      {!p.isDir && canWrite && (
        <button type="button" className="btn" onClick={() => void toggle()}>
          {p.lockedBy ? "Déverrouiller" : "Verrouiller pour édition"}
        </button>
      )}
      {!p.isDir && !canWrite && <p className="muted">Accès en lecture seule : verrouillage indisponible.</p>}
      {error && <p className="error-text">{error}</p>}
      <CachePanel />
    </div>
  );
}
