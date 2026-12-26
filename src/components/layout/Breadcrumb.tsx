import type { Crumb } from "../../lib/places";

export function Breadcrumb({ crumbs, onNavigate }: { crumbs: Crumb[]; onNavigate: (p: string) => void }) {
  return (
    <nav className="crumbs" aria-label="Chemin">
      {crumbs.map((c, i) => (
        <span key={`${c.path}-${i}`} className="crumb">
          {i > 0 && <span className="sep" aria-hidden="true">›</span>}
          <button type="button" onClick={() => onNavigate(c.path)}>
            {c.label}
          </button>
        </span>
      ))}
    </nav>
  );
}
