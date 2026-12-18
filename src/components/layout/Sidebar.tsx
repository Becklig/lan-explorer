import type { RemoteSummary } from "../../types";
import { DiskIcon, GearIcon, HistoryIcon, MonitorIcon, UsersIcon } from "../icons";
import { TreeView } from "./TreeView";

type Props = {
  session: string | null;
  current: string;
  sessions: RemoteSummary[];
  onNavigate: (path: string) => void;
  onSelectSession: (id: string | null) => void;
  onLeave: (id: string) => void;
  onSessions: () => void;
  onBackups: () => void;
  onSettings: () => void;
  onHostPanel: () => void;
};

export function Sidebar({
  session,
  current,
  sessions,
  onNavigate,
  onSelectSession,
  onLeave,
  onSessions,
  onBackups,
  onSettings,
  onHostPanel,
}: Props) {
  return (
    <aside className="sidebar">
      <p className="side-title">Raccourcis</p>
      <nav className="shortcuts">
        <button
          type="button"
          className={session === null && current === "" ? "active" : ""}
          onClick={() => (session === null ? onNavigate("") : onSelectSession(null))}
        >
          <DiskIcon size={16} /> Disque Hôte
        </button>
        <button type="button" onClick={onBackups}>
          <HistoryIcon size={16} /> Mes Backups
        </button>
        <button type="button" onClick={onSessions}>
          <MonitorIcon size={16} /> Sessions actives
        </button>
        <button type="button" onClick={onSettings}>
          <GearIcon size={16} /> Réglages
        </button>
        <button type="button" onClick={onHostPanel}>
          <UsersIcon size={16} /> Invités
        </button>
      </nav>

      {sessions.length > 0 && (
        <>
          <p className="side-title">Connexions</p>
          <div className="shortcuts">
            {sessions.map((s) => (
              <div key={s.id} className={"session-item" + (session === s.id ? " active" : "")}>
                <button
                  type="button"
                  className="session-open"
                  onClick={() => (session === s.id ? onNavigate("") : onSelectSession(s.id))}
                >
                  <MonitorIcon size={16} /> <span className="tree-name">{s.name}</span>
                </button>
                <button
                  type="button"
                  className="session-leave"
                  aria-label={`Quitter ${s.name}`}
                  title="Se déconnecter"
                  onClick={() => onLeave(s.id)}
                >
                  ×
                </button>
              </div>
            ))}
          </div>
        </>
      )}

      <hr />
      <TreeView current={current} session={session} onNavigate={onNavigate} />
    </aside>
  );
}
