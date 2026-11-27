import { useCallback, useEffect, useMemo, useState } from "react";
import "./styles/theme-light.css";
import "./styles/theme-dark.css";
import "./styles/global.css";
import { api } from "./lib/tauri";
import { useFileSystem } from "./hooks/useFileSystem";
import { useViewMode } from "./stores/viewStore";
import type { FileEntry } from "./types";
import { Sidebar } from "./components/layout/Sidebar";
import { Toolbar } from "./components/layout/Toolbar";
import { StatusBar } from "./components/layout/StatusBar";
import { FileGrid } from "./components/explorer/FileGrid";
import { FileList } from "./components/explorer/FileList";
import { ContextMenu, type MenuState } from "./components/explorer/ContextMenu";
import { JoinSessionDialog } from "./components/dialogs/JoinSessionDialog";
import { InviteDialog } from "./components/dialogs/InviteDialog";
import { PropertiesDialog } from "./components/dialogs/properties/PropertiesDialog";

type Dialog = "join" | "invite" | null;

export default function App() {
  const explorer = useFileSystem();
  const [viewMode, setViewMode] = useViewMode();
  const [search, setSearch] = useState("");
  const [selected, setSelected] = useState<string | null>(null);
  const [dialog, setDialog] = useState<Dialog>(null);
  const [propsPath, setPropsPath] = useState<string | null>(null);
  const [menu, setMenu] = useState<MenuState | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const { path, navigate, back, forward, refresh } = explorer;

  const visible = useMemo(() => {
    const q = search.trim().toLowerCase();
    return explorer.entries.filter((e) => !e.hidden && (q === "" || e.name.toLowerCase().includes(q)));
  }, [explorer.entries, search]);

  useEffect(() => {
    setSelected(null);
    setSearch("");
  }, [path]);

  useEffect(() => {
    if (!notice) return;
    const id = window.setTimeout(() => setNotice(null), 5000);
    return () => window.clearTimeout(id);
  }, [notice]);

  useEffect(() => {
    if (!menu) return;
    const close = () => setMenu(null);
    window.addEventListener("click", close);
    window.addEventListener("blur", close);
    return () => {
      window.removeEventListener("click", close);
      window.removeEventListener("blur", close);
    };
  }, [menu]);

  const openEntry = useCallback(
    (entry: FileEntry) => {
      if (entry.isDir) navigate(entry.path);
      else setNotice("L'ouverture des fichiers arrive avec le cache local (phase 2).");
    },
    [navigate],
  );

  const toggleLock = useCallback(
    async (entry: FileEntry) => {
      try {
        if (entry.lockedBy) await api.unlock(entry.path);
        else await api.lock(entry.path);
        refresh();
      } catch (e) {
        setNotice(String(e));
      }
    },
    [refresh],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (dialog || propsPath !== null) return;
      if ((e.target as HTMLElement).tagName === "INPUT") return;
      const current = visible.find((v) => v.path === selected);
      if (e.altKey && e.key === "ArrowLeft") back();
      else if (e.altKey && e.key === "ArrowRight") forward();
      else if (e.altKey && e.key === "Enter") setPropsPath(current ? current.path : path);
      else if (e.key === "Enter" && current) openEntry(current);
      else if (e.key === "Escape") {
        setSelected(null);
        setMenu(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [dialog, propsPath, visible, selected, path, back, forward, openEntry]);

  const title = ["Disque Hôte", ...(path ? path.split("/") : [])].join(" / ");

  const viewProps = {
    entries: visible,
    selected,
    onSelect: setSelected,
    onOpen: openEntry,
    onMenu: (entry: FileEntry, x: number, y: number) => setMenu({ x, y, entry }),
  };

  return (
    <div className="app">
      <Sidebar
        current={path}
        onNavigate={navigate}
        onSessions={() => setDialog("join")}
        onBackups={() => setNotice("Mes Backups : disponible en phase 3.")}
      />
      <div className="main">
        <Toolbar
          path={path}
          canBack={explorer.canBack}
          canForward={explorer.canForward}
          onBack={back}
          onForward={forward}
          onNavigate={navigate}
          search={search}
          onSearch={setSearch}
          viewMode={viewMode}
          onViewMode={setViewMode}
          onInvite={() => setDialog("invite")}
          onBackup={() => setNotice("Backup : disponible en phase 3.")}
        />
        <h1 className="path-title">{title}</h1>
        <main
          className="content"
          onClick={() => {
            setSelected(null);
            setMenu(null);
          }}
          onContextMenu={(e) => {
            e.preventDefault();
            setMenu({ x: e.clientX, y: e.clientY, entry: null });
          }}
        >
          {explorer.error ? (
            <div className="empty">
              <p>Impossible d'afficher ce dossier.</p>
              <small>{explorer.error}</small>
            </div>
          ) : visible.length === 0 ? (
            <div className="empty">
              <p>{search ? "Aucun résultat dans ce dossier." : "Ce dossier est vide."}</p>
            </div>
          ) : viewMode === "grid" ? (
            <FileGrid {...viewProps} />
          ) : (
            <FileList {...viewProps} />
          )}
        </main>
        <StatusBar count={visible.length} notice={notice} />
      </div>

      {menu && (
        <ContextMenu
          menu={menu}
          onClose={() => setMenu(null)}
          onOpen={openEntry}
          onToggleLock={(entry) => void toggleLock(entry)}
          onProperties={(p) => setPropsPath(p ?? path)}
          onRefresh={refresh}
        />
      )}
      {dialog === "join" && <JoinSessionDialog onClose={() => setDialog(null)} />}
      {dialog === "invite" && <InviteDialog onClose={() => setDialog(null)} />}
      {propsPath !== null && (
        <PropertiesDialog path={propsPath} onClose={() => setPropsPath(null)} onChanged={refresh} />
      )}
    </div>
  );
}
