import { useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import type { SessionInfo } from "../../types";
import { Modal } from "../common/Modal";
import { CameraIcon, MonitorIcon } from "../icons";

export function JoinSessionDialog({ onClose }: { onClose: () => void }) {
  const [pin, setPin] = useState("");
  const [sessions, setSessions] = useState<SessionInfo[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    api.discoverSessions().then(setSessions).catch(() => setSessions([]));
  }, []);

  const onPin = (value: string) => {
    const digits = value.replace(/\D/g, "").slice(0, 6);
    setPin(digits.length > 3 ? `${digits.slice(0, 3)} ${digits.slice(3)}` : digits);
  };

  const join = async () => {
    setBusy(true);
    setError(null);
    try {
      await api.joinSession(pin.replace(/\s/g, ""));
      onClose();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const n = sessions.length;

  return (
    <Modal
      title="Rejoindre une session LAN"
      subtitle="Code d'invitation ou QR code"
      width={560}
      onClose={onClose}
      footer={
        <>
          <span className="muted grow">
            {n} session{n > 1 ? "s" : ""} active{n > 1 ? "s" : ""} sur le réseau local.
          </span>
          <button
            type="button"
            className="btn primary"
            disabled={busy || pin.replace(/\s/g, "").length !== 6}
            onClick={() => void join()}
          >
            Rejoindre
          </button>
          <button type="button" className="btn" onClick={onClose}>
            Annuler
          </button>
        </>
      }
    >
      <input
        className="pin-input"
        inputMode="numeric"
        placeholder="Code PIN à 6 chiffres (ex. 347 892)"
        value={pin}
        onChange={(e) => onPin(e.target.value)}
        aria-label="Code PIN à 6 chiffres"
        autoFocus
      />
      <div className="center">
        <button type="button" className="btn" disabled title="Disponible en phase 2">
          <CameraIcon size={15} /> Scanner le QR code
        </button>
      </div>
      {error && <p className="error-text">{error}</p>}
      <ul className="session-list">
        {sessions.length === 0 && <li className="muted">Aucune session détectée sur le réseau local.</li>}
        {sessions.map((s) => (
          <li key={s.id}>
            <MonitorIcon />
            <div>
              <strong>{s.name}</strong>
              <small>(en ligne, {s.address})</small>
            </div>
            <span>{s.state}</span>
          </li>
        ))}
      </ul>
    </Modal>
  );
}
