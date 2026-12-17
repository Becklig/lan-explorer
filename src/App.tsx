import { useCallback, useEffect, useState } from "react";
import "./styles/theme-light.css";
import "./styles/theme-dark.css";
import "./styles/global.css";
import { api } from "./lib/tauri";
import { saveCacheLimit, savedCacheLimit } from "./stores/cacheStore";
import type { RemoteSummary } from "./types";
import { Workspace } from "./Workspace";
import { JoinSessionDialog } from "./components/dialogs/JoinSessionDialog";

export default function App() {
  const [source, setSource] = useState<string | null>(null);
  const [sessions, setSessions] = useState<RemoteSummary[]>([]);
  const [joinOpen, setJoinOpen] = useState(false);
  const [banner, setBanner] = useState<string | null>(null);

  const refreshSessions = useCallback(() => {
    api.listConnected().then(setSessions).catch(() => setSessions([]));
  }, []);

  useEffect(() => {
    refreshSessions();
  }, [refreshSessions]);

  // Réapplique la limite de cache choisie lors d'une session précédente.
  useEffect(() => {
    const mb = savedCacheLimit();
    if (mb !== null) void saveCacheLimit(mb);
  }, []);

  const active = sessions.find((s) => s.id === source) ?? null;

  const leave = useCallback(
    async (id: string) => {
      await api.leaveSession(id).catch(() => undefined);
      if (source === id) setSource(null);
      refreshSessions();
    },
    [source, refreshSessions],
  );

  const lost = useCallback(() => {
    setSource(null);
    refreshSessions();
    setBanner(
      "Connexion perdue avec l'hôte. Vérifiez qu'il est allumé et connecté au réseau, puis reconnectez-vous.",
    );
  }, [refreshSessions]);

  return (
    <>
      {banner && (
        <div className="banner" role="alert">
          <span>{banner}</span>
          <button
            type="button"
            className="btn"
            onClick={() => {
              setBanner(null);
              setJoinOpen(true);
            }}
          >
            Se reconnecter
          </button>
          <button type="button" className="btn" onClick={() => setBanner(null)}>
            Fermer
          </button>
        </div>
      )}
      <Workspace
        key={active ? active.id : "local"}
        session={active ? active.id : null}
        sessionName={active ? active.name : null}
        canWrite={active ? active.write : true}
        sessions={sessions}
        onSelectSession={setSource}
        onLeave={(id) => void leave(id)}
        onOpenJoin={() => setJoinOpen(true)}
        onSessionLost={lost}
      />
      {joinOpen && (
        <JoinSessionDialog
          onClose={() => setJoinOpen(false)}
          onJoined={(s) => {
            refreshSessions();
            setSource(s.id);
            setJoinOpen(false);
          }}
          onOpenSession={(id) => {
            setSource(id);
            setJoinOpen(false);
          }}
        />
      )}
    </>
  );
}
