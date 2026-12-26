import type { Scope } from '../engine/contract';
import type { Store } from '../services/store';
import { useStore } from './hooks/useStore';
import { FileIcon, Icon } from './Icon';

export function Breadcrumbs({ name, title, scopes }: { name: string; title: string; scopes: Store<Scope[]> }) {
  const path = useStore(scopes);
  return (
    <nav className="breadcrumbs" aria-label="Breadcrumbs">
      <span className="crumb"><FileIcon name={name} />{title}</span>
      {path.map((s, i) => (
        <span key={i} className="crumb">
          <Icon name="chevron-right" className="crumb-sep" />
          <Icon name="symbol-method" className={`symbol symbol-${s.kind}`} />
          {s.name}
        </span>
      ))}
    </nav>
  );
}
