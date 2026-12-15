import { useCallback, useEffect, useState } from "react";
import { api } from "../../../lib/tauri";
import { formatDateShort } from "../../../lib/format";
import { useTauriEvent } from "../../../hooks/useTauriEvent";
import type { GuestInfo, TrustedInfo } from "../../../types";

type Props = { session: string | null; canWrite: boolean };

const rights = (write: boolean) => (write ? "Lecture et écriture" : "Lecture seule");
const scopeLabel = (scope: string) => (scope === "" ? "Tout le disque" : scope);

export function AccessTab({ session, canWrite }: Props) {
  const [guests, setGuests] = useState<GuestInfo[]>([]);
  const [trusted, setTrusted] = useState<TrustedInfo[]>([]);

  const load = useCallback(() => {
    if (session !== null) return;
    api.listGuests().then(setGuests).catch(() => setGuests([]));
    api.listTrusted().then(setTrusted).catch(() => setTrusted([]));
  }, [session]);

  useEffect(() => {
    load();
  }, [load]);
  useTauriEvent("guests-changed", load);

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
              {scopeLabel(g.scope)} · {rights(g.write)}
            </small>
          </li>
        ))}
      </ul>
      {guests.length === 0 && <p className="muted">Aucun invité connecté.</p>}

      <p className="list-title">Appareils mémorisés</p>
      <ul className="guest-list">
        {trusted.map((t) => (
          <li key={t.deviceId} className="trusted-row">
            <div>
              <strong>{t.name}</strong>
              <small>
                {scopeLabel(t.scope)} · {rights(t.write)} · dernière connexion {formatDateShort(t.lastSeen)}
              </small>
            </div>
            <button
              type="button"
              className="btn"
              onClick={() => {
                void api.revokeDevice(t.deviceId).then(load);
              }}
            >
              Révoquer
            </button>
          </li>
        ))}
      </ul>
      {trusted.length === 0 && (
        <p className="muted">Aucun appareil mémorisé. Cochez « Mémoriser cet appareil » dans « Inviter ».</p>
      )}
    </div>
  );
}
