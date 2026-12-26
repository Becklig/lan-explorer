import { THIS_PC } from "../../lib/places";
import type { Place, RemoteSummary } from "../../types";
import {
  ChevronLeft,
  DriveIcon,
  GearIcon,
  HistoryIcon,
  HomeIcon,
  MonitorIcon,
  NetworkIcon,
  UsersIcon,
} from "../icons";
import { PlaceIcon } from "../PlaceIcon";
import { TreeNode } from "./TreeView";

type Props = {
  session: string | null;
  current: string;
  places: Place[];
  pcLabel: string;
  refreshKey: number;
  sessions: RemoteSummary[];
  onNavigate: (path: string) => void;
  onSelectSession: (id: string | null) => void;
  onLeave: (id: string) => void;
  onSessions: () => void;
  onBackups: () => void;
  onSettings: () => void;
  onHostPanel: () => void;
};

export function Sidebar(p: Props) {
  const folders = p.places.filter((x) => x.kind === "folder");
  const drives = p.places.filter((x) => x.kind === "drive");
  const tree = {
    current: p.current,
    session: p.session,
    refreshKey: p.refreshKey,
    onNavigate: p.onNavigate,
  };

  return (
    <aside className="sidebar">
      {p.session !== null && (
        <button type="button" className="side-row" onClick={() => p.onSelectSession(null)}>
          <ChevronLeft size={16} /> Revenir à mon PC
        </button>
      )}

      <ul className="tree">
        <TreeNode path="" label="Disque Hôte" icon={<HomeIcon size={16} />} depth={0} {...tree} />
      </ul>
      {folders.map((f) => (
        <button
          key={f.id}
          type="button"
          className={"side-row quick" + (p.current === f.path ? " active" : "")}
          onClick={() => p.onNavigate(f.path)}
        >
          <PlaceIcon id={f.id} /> {f.name}
        </button>
      ))}
      <hr />

      <button
        type="button"
        className={"side-row" + (p.current === THIS_PC ? " active" : "")}
        onClick={() => p.onNavigate(THIS_PC)}
      >
        <MonitorIcon size={16} /> {p.pcLabel}
      </button>
      <ul className="tree">
        {drives.map((d) => (
          <TreeNode key={d.id} path={d.path} label={d.name} icon={<DriveIcon size={16} />} depth={1} {...tree} />
        ))}
      </ul>
      <hr />

      <p className="side-title">Réseau</p>
      <button type="button" className="side-row" onClick={p.onSessions}>
        <NetworkIcon size={16} /> Sessions actives
      </button>
      {p.sessions.map((s) => (
        <div key={s.id} className={"session-item" + (p.session === s.id ? " active" : "")}>
          <button
            type="button"
            className="session-open"
            onClick={() => (p.session === s.id ? p.onNavigate("") : p.onSelectSession(s.id))}
          >
            <MonitorIcon size={16} /> <span className="tree-name">{s.name}</span>
          </button>
          <button
            type="button"
            className="session-leave"
            aria-label={`Quitter ${s.name}`}
            title="Se déconnecter"
            onClick={() => p.onLeave(s.id)}
          >
            ×
          </button>
        </div>
      ))}
      <hr />

      <button type="button" className="side-row" onClick={p.onBackups}>
        <HistoryIcon size={16} /> Mes Backups
      </button>
      <button type="button" className="side-row" onClick={p.onHostPanel}>
        <UsersIcon size={16} /> Invités
      </button>
      <button type="button" className="side-row" onClick={p.onSettings}>
        <GearIcon size={16} /> Réglages
      </button>
    </aside>
  );
}
