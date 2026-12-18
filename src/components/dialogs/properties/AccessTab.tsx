import { useCallback, useEffect, useState } from "react";
import { api } from "../../../lib/tauri";
import { formatDateShort } from "../../../lib/format";
import { useTauriEvent } from "../../../hooks/useTauriEvent";
import type { GuestInfo, TrustedInfo } from "../../../types";

type Props = { session: string | null; canWrite: boolean };

const scopeLabel = (scope: string) => (scope === "" ? "Tout le disque" : scope);
const rights = (write: boolean, del: string) =>
  write
    ? `Lecture et écriture, ${del === "deny" ? "suppression interdite" : del === "allow" ? "suppression libre" : "suppression avec confirmation"}`
    : "Lecture seule";

/** Résumé des accès. Les droits se modifient dans le panneau « Invités » de la barre latérale. */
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
        <dd>Vous (hôte) : tous les droits</dd>
      </dl>

      <p className="list-title">Connectés maintenant</p>
      <ul className="guest-list">
        {guests.map((g) => (
          <li key={g.id}>
            <strong>{g.name}</strong>
            <small>
              {scopeLabel(g.scope)} · {rights(g.write, g.delete)}
            </small>
          </li>
        ))}
      </ul>
      {guests.length === 0 && <p className="muted">Aucun invité connecté.</p>}

      <p className="list-title">Appareils autorisés</p>
      <ul className="guest-list">
        {trusted.map((t) => (
          <li key={t.deviceId}>
            <strong>{t.name}</strong>
            <small>
              {scopeLabel(t.scope)} · {rights(t.write, t.delete)} · dernière connexion {formatDateShort(t.lastSeen)}
            </small>
          </li>
        ))}
      </ul>
      {trusted.length === 0 && <p className="muted">Aucun appareil mémorisé.</p>}
      <p className="muted">Pour modifier les droits ou révoquer un appareil : bouton « Invités » de la barre latérale.</p>
    </div>
  );
}
