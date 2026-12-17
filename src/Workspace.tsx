import { useCallback, useEffect, useMemo, useState } from "react";
import { api } from "./lib/tauri";
import { useFileSystem } from "./hooks/useFileSystem";
import { useTauriEvent } from "./hooks/useTauriEvent";
import { useViewMode } from "./stores/viewStore";
import type { FileEntry, RemoteSummary, TransferProgress } from "./types";
import { Sidebar } from "./components/layout/Sidebar";
import { Toolbar } from "./components/layout/Toolbar";
import { StatusBar } from "./components/layout/StatusBar";
import { FileGrid } from "./components/explorer/FileGrid";
import { FileList } from "./components/explorer/FileList";
import { ContextMenu, type MenuState } from "./components/explorer/ContextMenu";
import { InviteDialog } from "./components/dialogs/InviteDialog";
import { BackupsDialog } from "./components/dialogs/BackupsDialog";
import { SettingsDialog } from "./components/dialogs/SettingsDialog";
import { PropertiesDialog } from "./components/dialogs/properties/PropertiesDialog";

type Props = {
  session: string | null;
  sessionName: string | null;
  canWrite: boolean;
  sessions: RemoteSummary[];
  onSelectSession: (id: string | null) => void;
  onLeave: (id: string) => void;
  onOpenJoin: () => void;
  onSessionLost: () => void;
};

export function Workspace({
  session,
  sessionName,
  canWrite,
  sessions,
  onSelectSession,
  onLeave,
  onOpenJoin,
  onSessionLost,
}: Props) {
  const explorer = useFileSystem(session);
  const [viewMode, setViewMode] = useViewMode();
  const [search, setSearch] = useState("");
  const [selected, setSelected] = useState<string | null>(null);
  const [inviteOpen, setInviteOpen] = useState(false);
  const [backupsOpen, setBackupsOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [transfer, setTransfer] = useState<TransferProgress | null>(null);
  const [propsPath, setPropsPath] = useState<string | null>(null);
  const [menu, setMenu] = useState<MenuState | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const { path, error, navigate, back, forward, refresh } = explorer;
  const rootLabel = sessionName ?? "Disque Hôte";

  const visible = useMemo(() => {
    const q = search.trim().toLowerCase();
    return explorer.entries.filter((e) => !e.hidden && (q === "" || e.name.toLowerCase().includes(q)));
  }, [explorer.entries, search]);

  // Les verrous posés par des invités ou leur arrivée rafraîchissent le disque local.
  const refreshLocal = useCallback(() => {
    if (session === null) refresh();
  }, [session, refresh]);
  useTauriEvent("locks-changed", refreshLocal);
  useTauriEvent("guests-changed", refreshLocal);
  useTauriEvent<TransferProgress>("transfer-progress", (t) => setTransfer(t.done >= t.total ? null : t));
  useTauriEvent<string>("guest-joined", (name) => {
    if (session === null) setNotice(`${name} s'est connecté à votre disque.`);
  });
  useTauriEvent<string>("guest-left", (name) => {
    if (session === null) setNotice(`${name} s'est déconnecté.`);
  });
  useTauriEvent<string>("file-updated", (text) => {
    if (session === null) setNotice(text);
  });
  useEffect(() => {
    if (!transfer) return;
    const id = window.setTimeout(() => setTransfer(null), 5000);
    return () => window.clearTimeout(id);
  }, [transfer]);

  useEffect(() => {
    if (error && error.includes("Connexion perdue")) onSessionLost();
  }, [error, onSessionLost]);

  useEffect(() => {
    setSelected(null);
    setSearch("");
  }, [path]);

  useEffect(() => {
    if (!notice) return;
    const id = window.setTimeout(() => setNotice(null), 8000);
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
      if (entry.isDir) {
        navigate(entry.path);
        return;
      }
      setNotice(session ? `Ouverture de ${entry.name}…` : `Ouverture de ${entry.name}`);
      api
        .openFile(entry.path, session, false)
        .then((r) => setNotice(r.fromCache ? `${entry.name} ouvert (copie en cache).` : `${entry.name} ouvert.`))
        .catch((e) => setNotice(String(e)));
    },
    [navigate, session],
  );

  const editEntry = useCallback(
    (entry: FileEntry) => {
      setNotice(`Verrouillage et ouverture de ${entry.name}…`);
      api
        .openFile(entry.path, session, true)
        .then(() => {
          refresh();
          setNotice(
            session
              ? `${entry.name} verrouillé et ouvert. Modifiez-le, enregistrez, puis « Envoyer mes modifications ».`
              : `${entry.name} verrouillé et ouvert. Déverrouillez-le quand vous avez terminé.`,
          );
        })
        .catch((e) => setNotice(String(e)));
    },
    [session, refresh],
  );

  const sendEntry = useCallback(
    (entry: FileEntry) => {
      setNotice(`Envoi de ${entry.name}…`);
      api
        .sendChanges(entry.path, session)
        .then(() => {
          refresh();
          setNotice("Modifications envoyées. Le fichier reste verrouillé : déverrouillez-le quand vous avez terminé.");
        })
        .catch((e) => setNotice(String(e)));
    },
    [session, refresh],
  );

  const toggleLock = useCallback(
    async (entry: FileEntry) => {
      try {
        if (entry.lockedBy) await api.unlock(entry.path, session);
        else await api.lock(entry.path, session);
        refresh();
      } catch (e) {
        setNotice(String(e));
      }
    },
    [refresh, session],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (inviteOpen || propsPath !== null) return;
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
  }, [inviteOpen, propsPath, visible, selected, path, back, forward, openEntry]);

  const title = [rootLabel, ...(path ? path.split("/") : [])].join(" / ");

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
        session={session}
        current={path}
        sessions={sessions}
        onNavigate={navigate}
        onSelectSession={onSelectSession}
        onLeave={onLeave}
        onSessions={onOpenJoin}
        onBackups={() => setBackupsOpen(true)}
        onSettings={() => setSettingsOpen(true)}
      />
      <div className="main">
        <Toolbar
          rootLabel={rootLabel}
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
          onInvite={() => setInviteOpen(true)}
          onBackup={() => setBackupsOpen(true)}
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
          {error ? (
            <div className="empty">
              <p>Impossible d'afficher ce dossier.</p>
              <small>{error}</small>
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
        <StatusBar count={visible.length} notice={notice} transfer={transfer} />
      </div>

      {menu && (
        <ContextMenu
          menu={menu}
          canWrite={canWrite}
          isRemote={session !== null}
          onClose={() => setMenu(null)}
          onOpen={openEntry}
          onEdit={editEntry}
          onSend={sendEntry}
          onToggleLock={(entry) => void toggleLock(entry)}
          onProperties={(p) => setPropsPath(p ?? path)}
          onRefresh={refresh}
        />
      )}
      {inviteOpen && <InviteDialog currentPath={session ? "" : path} onClose={() => setInviteOpen(false)} />}
      {settingsOpen && <SettingsDialog onClose={() => setSettingsOpen(false)} />}
      {backupsOpen && (
        <BackupsDialog
          session={session}
          sessionName={sessionName}
          sessions={sessions}
          path={path}
          onClose={() => setBackupsOpen(false)}
        />
      )}
      {propsPath !== null && (
        <PropertiesDialog
          path={propsPath}
          session={session}
          canWrite={canWrite}
          onClose={() => setPropsPath(null)}
          onChanged={refresh}
        />
      )}
    </div>
  );
}
