import { useCallback, useEffect, useMemo, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { api } from "./lib/tauri";
import { useFileSystem } from "./hooks/useFileSystem";
import { useTauriEvent } from "./hooks/useTauriEvent";
import { useViewMode } from "./stores/viewStore";
import type { FileEntry, Place, RemoteSummary, TransferProgress } from "./types";
import { Sidebar } from "./components/layout/Sidebar";
import { Toolbar } from "./components/layout/Toolbar";
import { StatusBar } from "./components/layout/StatusBar";
import { FileGrid } from "./components/explorer/FileGrid";
import { FileList } from "./components/explorer/FileList";
import { ContextMenu, type MenuState } from "./components/explorer/ContextMenu";
import { InviteDialog } from "./components/dialogs/InviteDialog";
import { BackupsDialog } from "./components/dialogs/BackupsDialog";
import { SettingsDialog } from "./components/dialogs/SettingsDialog";
import { HostPanel } from "./components/dialogs/HostPanel";
import { NameDialog } from "./components/dialogs/NameDialog";
import { ConfirmDialog } from "./components/dialogs/ConfirmDialog";
import { FolderPicker } from "./components/dialogs/FolderPicker";
import { PropertiesDialog } from "./components/dialogs/properties/PropertiesDialog";
import { DrivesView } from "./components/explorer/DrivesView";
import { buildCrumbs, THIS_PC } from "./lib/places";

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
  const [hostPanelOpen, setHostPanelOpen] = useState(false);
  const [namePrompt, setNamePrompt] = useState<"folder" | "file" | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<FileEntry | null>(null);
  const [uploadPicker, setUploadPicker] = useState(false);
  const [transfer, setTransfer] = useState<TransferProgress | null>(null);
  const [propsPath, setPropsPath] = useState<string | null>(null);
  const [menu, setMenu] = useState<MenuState | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const { path, error, navigate, back, forward, refresh } = explorer;
  const rootLabel = sessionName ?? "Disque Hôte";
  const [places, setPlaces] = useState<Place[]>([]);
  const [refreshKey, setRefreshKey] = useState(0);
  const atThisPc = path === THIS_PC;
  const pcLabel = sessionName ? `PC de ${sessionName}` : "Ce PC";

  useEffect(() => {
    api.listPlaces(session).then(setPlaces).catch(() => setPlaces([]));
  }, [session, refreshKey]);

  const refreshAll = useCallback(() => {
    refresh();
    setRefreshKey((k) => k + 1);
    setNotice("Affichage actualisé.");
  }, [refresh]);

  const dialogOpen =
    inviteOpen ||
    backupsOpen ||
    settingsOpen ||
    hostPanelOpen ||
    namePrompt !== null ||
    deleteTarget !== null ||
    uploadPicker ||
    propsPath !== null;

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

  /** Lance une action, rafraîchit la liste et affiche le résultat dans la barre d'état. */
  const report = useCallback(
    (promise: Promise<unknown>, okMessage: string) => {
      promise
        .then(() => {
          refresh();
          setNotice(okMessage);
        })
        .catch((e) => setNotice(String(e)));
    },
    [refresh],
  );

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
      report(
        api.sendChanges(entry.path, session),
        "Modifications envoyées. Le fichier reste verrouillé : déverrouillez-le quand vous avez terminé.",
      );
    },
    [session, report],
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

  const createItem = (kind: "folder" | "file", name: string) => {
    setNamePrompt(null);
    if (kind === "folder") {
      report(api.createFolder(path, name, session), `Dossier « ${name} » créé.`);
    } else {
      report(api.createFile(path, name, session), `Fichier « ${name} » créé.`);
    }
  };

  const confirmDelete = (entry: FileEntry) => {
    setDeleteTarget(null);
    setNotice(
      session
        ? "Demande de suppression envoyée à l'hôte, en attente de sa réponse…"
        : `Suppression de ${entry.name}…`,
    );
    report(
      api.deleteEntry(entry.path, session),
      session
        ? `${entry.name} supprimé (déplacé dans la corbeille de l'hôte).`
        : `${entry.name} déplacé dans la corbeille.`,
    );
  };

  const uploadPaths = useCallback(
    async (paths: string[]) => {
      if (session === null) return;
      for (const localPath of paths) {
        const name = localPath.split(/[\\/]/).pop() ?? localPath;
        setNotice(`Envoi de ${name}…`);
        try {
          await api.uploadFile(localPath, path, session);
          setNotice(`${name} envoyé.`);
        } catch (e) {
          setNotice(String(e));
          break;
        }
      }
      refresh();
    },
    [session, path, refresh],
  );

  // Glisser-déposer de fichiers dans la fenêtre : envoi vers le dossier affiché de l'hôte.
  useEffect(() => {
    if (session === null || !canWrite) return;
    let unlisten: (() => void) | null = null;
    let cancelled = false;
    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === "drop") void uploadPaths(event.payload.paths);
      })
      .then((fn) => {
        if (cancelled) fn();
        else unlisten = fn;
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
      if (unlisten) unlisten();
    };
  }, [session, canWrite, uploadPaths]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (dialogOpen) return;
      if ((e.target as HTMLElement).tagName === "INPUT") return;
      const current = visible.find((v) => v.path === selected);
      if (e.key === "F5") {
        e.preventDefault();
        refreshAll();
      } else if (e.altKey && e.key === "ArrowLeft") back();
      else if (e.altKey && e.key === "ArrowRight") forward();
      else if (e.altKey && e.key === "Enter") setPropsPath(current ? current.path : path);
      else if (e.key === "Enter" && current) openEntry(current);
      else if (e.key === "Delete" && current && canWrite) setDeleteTarget(current);
      else if (e.key === "Escape") {
        setSelected(null);
        setMenu(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [dialogOpen, visible, selected, path, canWrite, back, forward, openEntry, refreshAll]);

  const crumbs = buildCrumbs(path, places, rootLabel, pcLabel);
  const title = crumbs.map((c) => c.label).join(" / ");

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
        places={places}
        refreshKey={refreshKey}
        pcLabel={pcLabel}
        onNavigate={navigate}
        onSelectSession={onSelectSession}
        onLeave={onLeave}
        onSessions={onOpenJoin}
        onBackups={() => setBackupsOpen(true)}
        onSettings={() => setSettingsOpen(true)}
        onHostPanel={() => setHostPanelOpen(true)}
      />
      <div className="main">
        <Toolbar
          crumbs={crumbs}
          onRefresh={refreshAll}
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
            if (!atThisPc) setMenu({ x: e.clientX, y: e.clientY, entry: null });
          }}
        >
          {atThisPc ? (
            <DrivesView places={places} isRemote={session !== null} onOpen={navigate} />
          ) : error ? (
            <div className="empty">
              <p>Impossible d'afficher ce dossier.</p>
              <small>{error}</small>
            </div>
          ) : visible.length === 0 ? (
            <div className="empty">
              <p>{search ? "Aucun résultat dans ce dossier." : "Ce dossier est vide."}</p>
              {!search && canWrite && <small>Clic droit pour créer un dossier ou un fichier.</small>}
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
          canWrite={canWrite && !atThisPc}
          isRemote={session !== null}
          onClose={() => setMenu(null)}
          onOpen={openEntry}
          onEdit={editEntry}
          onSend={sendEntry}
          onToggleLock={(entry) => void toggleLock(entry)}
          onDelete={setDeleteTarget}
          onNewFolder={() => setNamePrompt("folder")}
          onNewFile={() => setNamePrompt("file")}
          onUpload={() => setUploadPicker(true)}
          onProperties={(p) => setPropsPath(p ?? path)}
          onRefresh={refresh}
        />
      )}
      {inviteOpen && <InviteDialog currentPath={session || atThisPc ? "" : path} onClose={() => setInviteOpen(false)} />}
      {settingsOpen && <SettingsDialog onClose={() => setSettingsOpen(false)} />}
      {hostPanelOpen && <HostPanel onClose={() => setHostPanelOpen(false)} />}
      {backupsOpen && (
        <BackupsDialog
          session={session}
          sessionName={sessionName}
          path={atThisPc ? "" : path}
          onClose={() => setBackupsOpen(false)}
        />
      )}
      {namePrompt && (
        <NameDialog
          title={namePrompt === "folder" ? "Nouveau dossier" : "Nouveau fichier"}
          label={namePrompt === "folder" ? "Nom du dossier" : "Nom du fichier (ex. notes.txt)"}
          confirmLabel="Créer"
          onConfirm={(name) => createItem(namePrompt, name)}
          onClose={() => setNamePrompt(null)}
        />
      )}
      {deleteTarget && (
        <ConfirmDialog
          title="Supprimer"
          message={
            session
              ? `Demander à l'hôte de supprimer « ${deleteTarget.name} » ? Selon vos droits, il devra autoriser la suppression ; l'élément est déplacé dans sa corbeille.`
              : `Déplacer « ${deleteTarget.name} » dans la corbeille ? Vous pourrez le récupérer depuis « Invités » → « Ouvrir la corbeille ».`
          }
          confirmLabel={session ? "Demander la suppression" : "Déplacer dans la corbeille"}
          onConfirm={() => confirmDelete(deleteTarget)}
          onClose={() => setDeleteTarget(null)}
        />
      )}
      {uploadPicker && (
        <FolderPicker
          start=""
          mode="file"
          onChoose={(localPath) => {
            setUploadPicker(false);
            void uploadPaths([localPath]);
          }}
          onCancel={() => setUploadPicker(false)}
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
