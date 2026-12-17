import { useCallback, useEffect, useState } from "react";
import { api } from "../../../lib/tauri";
import { formatDateShort, formatSize } from "../../../lib/format";
import { useTauriEvent } from "../../../hooks/useTauriEvent";
import type { GuestInfo, TrustedInfo } from "../../../types";

type Props = { session: string | null; canWrite: boolean };

const QUOTAS_MB = [0, 100, 1024, 5120, 20480, 102400];

const scopeLabel = (scope: string) => (scope === "" ? "Tout le disque" : scope);
const quotaLabel = (mb: number) =>
  mb === 0 ? "Coffre-fort désactivé" : mb >= 1024 ? `Coffre-fort ${mb / 1024} Go` : `Coffre-fort ${mb} Mo`;

function quotaOptions(current: number): number[] {
  return QUOTAS_MB.includes(current) ? QUOTAS_MB : [...QUOTAS_MB, current].sort((a, b) => a - b);
}

export function AccessTab({ session, canWrite }: Props) {
  const [guests, setGuests] = useState<GuestInfo[]>([]);
  const [trusted, setTrusted] = useState<TrustedInfo[]>([]);
  const [used, setUsed] = useState<Record<string, number>>({});
  const [confirm, setConfirm] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(() => {
    if (session !== null) return;
    api.listGuests().then(setGuests).catch(() => setGuests([]));
    api
      .listTrusted()
      .then((list) => {
        setTrusted(list);
        list
          .filter((t) => t.vault)
          .forEach((t) => {
            api
              .vaultUsage(t.deviceId)
              .then((bytes) => setUsed((prev) => ({ ...prev, [t.deviceId]: bytes })))
              .catch(() => undefined);
          });
      })
      .catch(() => setTrusted([]));
  }, [session]);

  useEffect(() => {
    load();
  }, [load]);
  useTauriEvent("guests-changed", load);

  const update = (deviceId: string, write: boolean, vaultMb: number) => {
    setError(null);
    api
      .updateDevice(deviceId, write, vaultMb)
      .then(load)
      .catch((e) => setError(String(e)));
  };

  if (session !== null) {
    return (
      <dl className="props">
        <dt>Vos droits :</dt>
        <dd>{canWrite ? "Lecture et écriture" : "Lecture seule"}</dd>
      </dl>
    );
  }

  return (
    <div>
      <dl className="props">
        <dt>Participants :</dt>
        <dd>Vous (hôte) : lecture et écriture</dd>
      </dl>

      <p className="list-title">Connectés maintenant</p>
      <ul className="guest-list">
        {guests.map((g) => (
          <li key={g.id}>
            <strong>{g.name}</strong>
            <small>
              {scopeLabel(g.scope)} · {g.write ? "Lecture et écriture" : "Lecture seule"}
            </small>
          </li>
        ))}
      </ul>
      {guests.length === 0 && <p className="muted">Aucun invité connecté.</p>}

      <p className="list-title">Appareils mémorisés</p>
      <ul className="guest-list">
        {trusted.map((t) => {
          const mb = t.vault ? Math.round(t.quota / 1048576) : 0;
          return (
            <li key={t.deviceId} className="trusted-row">
              <div>
                <strong>{t.name}</strong>
                <small>
                  {scopeLabel(t.scope)} · dernière connexion {formatDateShort(t.lastSeen)}
                </small>
                {t.vault && (
                  <small>
                    Coffre-fort : {formatSize(used[t.deviceId] ?? 0)} utilisés sur {formatSize(t.quota)} (chiffré,
                    illisible pour vous)
                  </small>
                )}
                <div className="rights-row">
                  <select
                    className="vault-select"
                    value={t.write ? "rw" : "ro"}
                    aria-label={`Droits de ${t.name}`}
                    onChange={(e) => update(t.deviceId, e.target.value === "rw", mb)}
                  >
                    <option value="ro">Lecture seule</option>
                    <option value="rw">Lecture et écriture</option>
                  </select>
                  <select
                    className="vault-select"
                    value={mb}
                    aria-label={`Coffre-fort de ${t.name}`}
                    onChange={(e) => update(t.deviceId, t.write, Number(e.target.value))}
                  >
                    {quotaOptions(mb).map((q) => (
                      <option key={q} value={q}>
                        {quotaLabel(q)}
                      </option>
                    ))}
                  </select>
                </div>
              </div>
              <div className="backup-actions">
                {t.vault &&
                  (confirm === t.deviceId ? (
                    <button
                      type="button"
                      className="btn"
                      onClick={() => {
                        void api.deleteVault(t.deviceId).then(() => {
                          setConfirm(null);
                          load();
                        });
                      }}
                    >
                      Confirmer : supprimer ses sauvegardes
                    </button>
                  ) : (
                    <button type="button" className="btn" onClick={() => setConfirm(t.deviceId)}>
                      Supprimer ses sauvegardes
                    </button>
                  ))}
                <button
                  type="button"
                  className="btn"
                  onClick={() => {
                    void api.revokeDevice(t.deviceId).then(load);
                  }}
                >
                  Révoquer
                </button>
              </div>
            </li>
          );
        })}
      </ul>
      {trusted.length === 0 && (
        <p className="muted">Aucun appareil mémorisé. Cochez « Mémoriser cet appareil » dans « Inviter ».</p>
      )}
      {error && <p className="error-text">{error}</p>}
    </div>
  );
}
