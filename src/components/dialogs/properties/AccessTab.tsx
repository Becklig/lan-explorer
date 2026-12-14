import { useCallback, useEffect, useState } from "react";
import { api } from "../../../lib/tauri";
import { useTauriEvent } from "../../../hooks/useTauriEvent";
import type { GuestInfo } from "../../../types";

type Props = { session: string | null; canWrite: boolean };

export function AccessTab({ session, canWrite }: Props) {
  const [guests, setGuests] = useState<GuestInfo[]>([]);

  const load = useCallback(() => {
    if (session !== null) return;
    api.listGuests().then(setGuests).catch(() => setGuests([]));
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
      <ul className="guest-list">
        {guests.map((g) => (
          <li key={g.id}>
            <strong>{g.name}</strong>
            <small>
              {g.scope === "" ? "Tout le disque" : g.scope} · {g.write ? "Lecture et écriture" : "Lecture seule"}
            </small>
          </li>
        ))}
      </ul>
      {guests.length === 0 && (
        <p className="muted">Aucun invité connecté. Utilisez « Inviter » pour en ajouter.</p>
      )}
    </div>
  );
}
