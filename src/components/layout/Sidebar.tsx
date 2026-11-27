import { DiskIcon, HistoryIcon, MonitorIcon } from "../icons";
import { TreeView } from "./TreeView";

type Props = {
  current: string;
  onNavigate: (path: string) => void;
  onSessions: () => void;
  onBackups: () => void;
};

export function Sidebar({ current, onNavigate, onSessions, onBackups }: Props) {
  return (
    <aside className="sidebar">
      <p className="side-title">Raccourcis</p>
      <nav className="shortcuts">
        <button type="button" className={current === "" ? "active" : ""} onClick={() => onNavigate("")}>
          <DiskIcon size={16} /> Disque Hôte
        </button>
        <button type="button" onClick={onBackups}>
          <HistoryIcon size={16} /> Mes Backups
        </button>
        <button type="button" onClick={onSessions}>
          <MonitorIcon size={16} /> Sessions actives
        </button>
      </nav>
      <hr />
      <TreeView current={current} onNavigate={onNavigate} />
    </aside>
  );
}
