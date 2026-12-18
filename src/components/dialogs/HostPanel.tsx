import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import { actionLabel, formatDate, formatDateShort } from "../../lib/format";
import { useTauriEvent } from "../../hooks/useTauriEvent";
import type { ActivityEvent, GuestInfo, TrustedInfo } from "../../types";
import { Modal } from "../common/Modal";
import { ScopePicker } from "./ScopePicker";

const scopeLabel = (scope: string) => (scope === "" ? "Tout le disque" : scope);
const deleteLabel = (mode: string) =>
  mode === "deny" ? "suppression interdite" : mode === "allow" ? "suppression libre" : "suppression avec confirmation";

/** Panneau de l'hôte : invités connectés, droits des appareils autorisés, activité. */
export function HostPanel({ onClose }: { onClose: () => void }) {
  const [guests, setGuests] = useState<GuestInfo[]>([]);
  const [trusted, setTrusted] = useState<TrustedInfo[]>([]);
  const [activity, setActivity] = useState<ActivityEvent[]>([]);
  const [picking, setPicking] = useState<TrustedInfo | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(() => {
    api.listGuests().then(setGuests).catch(() => setGuests([]));
    api.listTrusted().then(setTrusted).catch(() => setTrusted([]));
    api.recentActivity(40).then(setActivity).catch(() => setActivity([]));
  }, []);

  useEffect(() => {
    load();
  }, [load]);
  useTauriEvent("guests-changed", load);
  useTauriEvent("locks-changed", load);

  const update = (t: TrustedInfo, patch: { write?: boolean; deleteMode?: string; scope?: string }) => {
    setError(null);
    api
      .updateDevice(t.deviceId, patch.write ?? t.write, patch.deleteMode ?? t.delete, patch.scope ?? t.scope)
      .then(load)
      .catch((e) => setError(String(e)));
  };

  if (picking) {
    return (
      <ScopePicker
        start={picking.scope}
        onChoose={(scope) => {
          update(picking, { scope });
          setPicking(null);
        }}
        onCancel={() => setPicking(null)}
      />
    );
  }

  return (
    <Modal
      title="Invités"
      subtitle="Gérez qui accède à votre disque et avec quels droits"
      width={720}
      onClose={onClose}
      footer={
        <>
          <button
            type="button"
            className="btn"
            onClick={() => {
              api
                .openTrash()
                .then((p) => setMessage(`Corbeille : ${p}`))
                .catch((e) => setError(String(e)));
            }}
          >
            Ouvrir la corbeille
          </button>
          <span className="grow" />
          <button type="button" className="btn primary" onClick={onClose}>
            Fermer
          </button>
        </>
      }
    >
      <p className="list-title">Connectés maintenant</p>
      <ul className="guest-list">
        {guests.map((g) => (
          <li key={g.id} className="trusted-row">
            <div>
              <strong>{g.name}</strong>
              <small>
                {scopeLabel(g.scope)} · {g.write ? "lecture et écriture" : "lecture seule"}
                {g.write ? ` · ${deleteLabel(g.delete)}` : ""} · connecté depuis {formatDate(g.since)}
              </small>
            </div>
            <button
              type="button"
              className="btn"
              onClick={() => {
                void api.kickGuest(g.id).then(load);
              }}
            >
              Déconnecter
            </button>
          </li>
        ))}
      </ul>
      {guests.length === 0 && <p className="muted">Aucun invité connecté.</p>}

      <p className="list-title">Appareils autorisés (reconnexion sans PIN)</p>
      <ul className="guest-list">
        {trusted.map((t) => (
          <li key={t.deviceId} className="trusted-row">
            <div>
              <strong>{t.name}</strong>
              <small>
                Dossier : {scopeLabel(t.scope)} · dernière connexion {formatDateShort(t.lastSeen)}
              </small>
              <div className="rights-row">
                <select
                  className="vault-select"
                  value={t.write ? "rw" : "ro"}
                  aria-label={`Droits de ${t.name}`}
                  onChange={(e) => update(t, { write: e.target.value === "rw" })}
                >
                  <option value="ro">Lecture seule</option>
                  <option value="rw">Lecture et écriture</option>
                </select>
                <select
                  className="vault-select"
                  value={t.delete}
                  disabled={!t.write}
                  aria-label={`Suppression pour ${t.name}`}
                  onChange={(e) => update(t, { deleteMode: e.target.value })}
                >
                  <option value="deny">Suppression interdite</option>
                  <option value="ask">Suppression avec ma confirmation</option>
                  <option value="allow">Suppression libre</option>
                </select>
                <button type="button" className="btn" onClick={() => setPicking(t)}>
                  Changer le dossier…
                </button>
              </div>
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
        <p className="muted">
          Aucun appareil mémorisé. Cochez « Mémoriser cet appareil » dans « Inviter » pour en ajouter.
        </p>
      )}

      <p className="list-title">Activité récente</p>
      <ul className="activity-list">
        {activity.map((e, i) => (
          <li key={`${e.time}-${i}`}>
            <span className="muted">{formatDate(e.time)}</span> · <strong>{e.actor}</strong> {actionLabel(e.action)} «{" "}
            {e.path} »
          </li>
        ))}
      </ul>
      {activity.length === 0 && <p className="muted">Aucune activité enregistrée.</p>}

      {message && <p className="notice-ok">{message}</p>}
      {error && <p className="error-text">{error}</p>}
    </Modal>
  );
}
