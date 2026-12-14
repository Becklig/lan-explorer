import { useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import type { RemoteSummary, SessionInfo } from "../../types";
import { Modal } from "../common/Modal";
import { CameraIcon, MonitorIcon } from "../icons";

type Props = {
  onClose: () => void;
  onJoined: (session: RemoteSummary) => void;
  onOpenSession: (id: string) => void;
};

export function JoinSessionDialog({ onClose, onJoined, onOpenSession }: Props) {
  const [pin, setPin] = useState("");
  const [sessions, setSessions] = useState<SessionInfo[]>([]);
  const [picked, setPicked] = useState<string | null>(null);
  const [manual, setManual] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const load = () => {
      api.discoverSessions().then(setSessions).catch(() => setSessions([]));
    };
    load();
    const id = window.setInterval(load, 2000);
    return () => window.clearInterval(id);
  }, []);

  const onPin = (value: string) => {
    const digits = value.replace(/\D/g, "").slice(0, 6);
    setPin(digits.length > 3 ? `${digits.slice(0, 3)} ${digits.slice(3)}` : digits);
  };

  const address = manual.trim() !== "" ? manual.trim() : (picked ?? "");
  const digits = pin.replace(/\s/g, "");

  const join = async () => {
    setBusy(true);
    setError(null);
    try {
      const session = await api.joinSession(address, digits);
      onJoined(session);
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
      width={580}
      onClose={onClose}
      footer={
        <>
          <span className="muted grow">
            {n} session{n > 1 ? "s" : ""} active{n > 1 ? "s" : ""} sur le réseau local.
          </span>
          <button
            type="button"
            className="btn primary"
            disabled={busy || digits.length !== 6 || address === ""}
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
        <button type="button" className="btn" disabled title="Scan du QR code : bientôt disponible">
          <CameraIcon size={15} /> Scanner le QR code
        </button>
      </div>

      <ul className="session-list">
        {sessions.length === 0 && (
          <li className="muted">Aucune session détectée. Vous pouvez saisir son adresse ci-dessous.</li>
        )}
        {sessions.map((s) => (
          <li key={s.id} className={"session-row" + (picked === s.address ? " picked" : "")}>
            <button
              type="button"
              className="session-btn"
              onClick={() => (s.sessionId ? onOpenSession(s.sessionId) : setPicked(s.address))}
            >
              <MonitorIcon />
              <span className="session-text">
                <strong>{s.name}</strong>
                <small>(en ligne, {s.address})</small>
              </span>
              <span>{s.state === "connected" ? "Connecté" : "Demander l'accès"}</span>
            </button>
          </li>
        ))}
      </ul>

      <input
        className="manual-address"
        placeholder="Ou saisir l'adresse de l'hôte (ex. 192.168.1.10:47474)"
        value={manual}
        onChange={(e) => setManual(e.target.value)}
        aria-label="Adresse de l'hôte"
      />
      {error && <p className="error-text">{error}</p>}
    </Modal>
  );
}
