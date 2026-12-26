import type { Crumb } from "../../lib/places";
import type { ViewMode } from "../../types";
import {
  ChevronLeft,
  ChevronRight,
  CloudIcon,
  GridIcon,
  ListIcon,
  PlusIcon,
  RefreshIcon,
  SearchIcon,
  UpIcon,
} from "../icons";
import { Breadcrumb } from "./Breadcrumb";

type Props = {
  crumbs: Crumb[];
  canBack: boolean;
  canForward: boolean;
  onBack: () => void;
  onForward: () => void;
  onNavigate: (path: string) => void;
  search: string;
  onSearch: (value: string) => void;
  onRefresh: () => void;
  viewMode: ViewMode;
  onViewMode: (mode: ViewMode) => void;
  onInvite: () => void;
  onBackup: () => void;
};

export function Toolbar(p: Props) {
  const parent = p.crumbs.length > 1 ? p.crumbs[p.crumbs.length - 2].path : null;
  return (
    <header className="toolbar">
      <div className="nav">
        <button type="button" disabled={!p.canBack} onClick={p.onBack} aria-label="Précédent" title="Précédent (Alt+←)">
          <ChevronLeft />
        </button>
        <button type="button" disabled={!p.canForward} onClick={p.onForward} aria-label="Suivant" title="Suivant (Alt+→)">
          <ChevronRight />
        </button>
        <button
          type="button"
          disabled={parent === null}
          onClick={() => parent !== null && p.onNavigate(parent)}
          aria-label="Dossier parent"
          title="Remonter d'un dossier"
        >
          <UpIcon />
        </button>
      </div>
      <Breadcrumb crumbs={p.crumbs} onNavigate={p.onNavigate} />
      <label className="search">
        <SearchIcon size={15} />
        <input
          type="search"
          placeholder="Rechercher"
          value={p.search}
          onChange={(e) => p.onSearch(e.target.value)}
          aria-label="Rechercher dans ce dossier"
        />
      </label>
      <button type="button" className="btn" onClick={p.onRefresh} title="Actualiser (F5)">
        <RefreshIcon size={15} /> Actualiser
      </button>
      <div className="seg" role="group" aria-label="Mode d'affichage">
        <button type="button" aria-pressed={p.viewMode === "grid"} onClick={() => p.onViewMode("grid")} title="Vue grille">
          <GridIcon size={16} />
        </button>
        <button type="button" aria-pressed={p.viewMode === "list"} onClick={() => p.onViewMode("list")} title="Vue liste">
          <ListIcon size={16} />
        </button>
      </div>
      <button type="button" className="btn primary" onClick={p.onInvite}>
        <PlusIcon size={15} /> Inviter
      </button>
      <button type="button" className="btn" onClick={p.onBackup}>
        <CloudIcon size={15} /> Backup
      </button>
    </header>
  );
}
