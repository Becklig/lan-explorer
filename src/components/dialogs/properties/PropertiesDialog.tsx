import { useCallback, useEffect, useState } from "react";
import { api } from "../../../lib/tauri";
import type { Properties } from "../../../types";
import { Modal } from "../../common/Modal";
import { AccessTab } from "./AccessTab";
import { BackupTab } from "./BackupTab";
import { GeneralTab } from "./GeneralTab";
import { LanSyncTab } from "./LanSyncTab";

type TabKey = "general" | "lan" | "backup" | "access";

const TABS: { key: TabKey; label: string }[] = [
  { key: "general", label: "Général" },
  { key: "lan", label: "État LAN" },
  { key: "backup", label: "Backup" },
  { key: "access", label: "Accès" },
];

type Props = {
  path: string;
  session: string | null;
  canWrite: boolean;
  onClose: () => void;
  onChanged: () => void;
};

export function PropertiesDialog({ path, session, canWrite, onClose, onChanged }: Props) {
  const [props, setProps] = useState<Properties | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [tab, setTab] = useState<TabKey>("general");

  const load = useCallback(() => {
    api
      .properties(path, session)
      .then((p) => {
        setProps(p);
        setError(null);
      })
      .catch((e) => setError(String(e)));
  }, [path, session]);

  useEffect(() => {
    load();
  }, [load]);

  return (
    <Modal
      title={props ? `Propriétés de : ${props.name}` : "Propriétés"}
      width={620}
      onClose={onClose}
      footer={
        <>
          <span className="grow" />
          <button type="button" className="btn primary" onClick={onClose}>
            OK
          </button>
          <button type="button" className="btn" onClick={onClose}>
            Annuler
          </button>
        </>
      }
    >
      <div className="tabs" role="tablist">
        {TABS.map((t) => (
          <button key={t.key} type="button" role="tab" aria-selected={tab === t.key} onClick={() => setTab(t.key)}>
            {t.label}
          </button>
        ))}
      </div>
      <div className="tab-panel" role="tabpanel">
        {error && <p className="error-text">{error}</p>}
        {props && tab === "general" && <GeneralTab p={props} />}
        {props && tab === "lan" && (
          <LanSyncTab
            p={props}
            session={session}
            canWrite={canWrite}
            onChanged={() => {
              load();
              onChanged();
            }}
          />
        )}
        {props && tab === "backup" && <BackupTab path={props.path} session={session} isDir={props.isDir} />}
        {props && tab === "access" && <AccessTab session={session} canWrite={canWrite} />}
      </div>
    </Modal>
  );
}
