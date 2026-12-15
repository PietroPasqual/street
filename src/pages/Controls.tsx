import { useState } from 'react';
import { controlTypes, devices, glossary } from '../data/devices';
import type { DeviceGuide } from '../data/types';

export function Controls() {
  const [tab, setTab] = useState<DeviceGuide['id']>('teclado');
  const device = devices.find((d) => d.id === tab)!;

  const onKey = (e: React.KeyboardEvent, index: number) => {
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
    const next = devices[(index + (e.key === 'ArrowRight' ? 1 : devices.length - 1)) % devices.length];
    setTab(next.id);
    document.getElementById(`tab-${next.id}`)?.focus();
  };

  return (
    <div className="page">
      <header className="page__header">
        <h1>Controles</h1>
        <p className="page__lede">Escolha o que você usa para jogar. Cada guia traz um layout de botões, os ajustes que fazem diferença e dicas para os comandos.</p>
      </header>

      <div role="tablist" aria-label="Tipo de controle" className="tabs">
        {devices.map((d, i) => (
          <button
            key={d.id}
            id={`tab-${d.id}`}
            role="tab"
            type="button"
            aria-selected={d.id === tab}
            aria-controls="device-panel"
            tabIndex={d.id === tab ? 0 : -1}
            onClick={() => setTab(d.id)}
            onKeyDown={(e) => onKey(e, i)}
          >
            {d.name}
          </button>
        ))}
      </div>

      <section id="device-panel" role="tabpanel" aria-labelledby={`tab-${device.id}`} className="device">
        <p className="device__intro">{device.intro}</p>

        <h2>Layout recomendado</h2>
        <ul className="keymap">
          {device.layout.map((k) => (
            <li key={k.key}>
              <kbd>{k.key}</kbd>
              <span>{k.action}</span>
            </li>
          ))}
        </ul>

        <h2>Ajustes</h2>
        <table className="settings">
          <tbody>
            {device.settings.map((s) => (
              <tr key={s.label}>
                <th scope="row">{s.label}</th>
                <td>
                  <strong>{s.value}</strong>
                  <span>{s.why}</span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>

        <h2>Dicas de execução</h2>
        <ul className="tips">
          {device.tips.map((t) => <li key={t}>{t}</li>)}
        </ul>
      </section>

      <section className="block">
        <h2>Clássico ou Moderno?</h2>
        <div className="compare">
          {controlTypes.map((c) => (
            <article key={c.name} className="compare__col">
              <h3>{c.name}</h3>
              <p>{c.summary}</p>
              <ul className="pros">{c.pros.map((p) => <li key={p}>{p}</li>)}</ul>
              <ul className="cons">{c.cons.map((p) => <li key={p}>{p}</li>)}</ul>
            </article>
          ))}
        </div>
      </section>

      <section className="block">
        <h2>Como ler os comandos</h2>
        <dl className="glossary">
          {glossary.map((g) => (
            <div key={g.term}>
              <dt>{g.term}</dt>
              <dd>{g.meaning}</dd>
            </div>
          ))}
        </dl>
      </section>
    </div>
  );
}
