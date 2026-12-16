import { getCharacter } from '../data/characters';
import { DIFFICULTY_LABEL, type Move } from '../data/types';
import { InputString } from '../components/InputString';
import { ComboRow } from '../components/ComboRow';
import { useApp } from '../state';

function MoveTable({ moves, caption }: { moves: Move[]; caption: string }) {
  return (
    <table className="moves">
      <caption>{caption}</caption>
      <thead>
        <tr><th scope="col">Golpe</th><th scope="col">Comando</th><th scope="col">Observação</th></tr>
      </thead>
      <tbody>
        {moves.map((mv) => (
          <tr key={mv.name + mv.input}>
            <th scope="row">{mv.name}</th>
            <td><InputString input={mv.input} /></td>
            <td>{mv.note ?? ''}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

export function CharacterDetail({ id }: { id: string }) {
  const { go } = useApp();
  const c = getCharacter(id);
  if (!c) {
    return (
      <div className="page">
        <p className="empty">Personagem não encontrado.</p>
        <button type="button" className="link" onClick={() => go('personagens')}>Voltar ao elenco</button>
      </div>
    );
  }
  return (
    <article className="page detail" style={{ '--accent': c.color } as React.CSSProperties}>
      <button type="button" className="link back" onClick={() => go('personagens')}>Voltar ao elenco</button>
      <header className="detail__header detail__banner">
        <h1 className="detail__name">{c.name}</h1>
        <p className="detail__facts">
          <span>{c.archetype}</span>
          <span className={`diff diff--${c.difficulty}`}>{DIFFICULTY_LABEL[c.difficulty]}</span>
          <span>{c.release}</span>
          <span>Ref.: {c.patch}</span>
        </p>
        <p className="detail__summary">{c.summary}</p>
        {c.review && <p className="review review--block">Parte deste conteúdo ainda não foi conferida. Revise no Training Mode.</p>}
      </header>

      <div className="split">
        <section>
          <h2>Pontos fortes</h2>
          <ul className="pros">{c.strengths.map((s) => <li key={s}>{s}</li>)}</ul>
        </section>
        <section>
          <h2>Pontos fracos</h2>
          <ul className="cons">{c.weaknesses.map((s) => <li key={s}>{s}</li>)}</ul>
        </section>
      </div>

      <section className="block">
        <h2>Plano de jogo</h2>
        <ol className="plan">{c.gamePlan.map((s) => <li key={s}>{s}</li>)}</ol>
      </section>

      <section className="block">
        <h2>Golpes-chave</h2>
        <MoveTable moves={c.keyMoves} caption="Os golpes que mais aparecem no jogo dele" />
      </section>

      <section className="block">
        <h2>Golpes especiais</h2>
        <MoveTable moves={c.specials} caption={`Especiais de ${c.name} no controle Clássico`} />
      </section>

      <section className="block">
        <h2>Super Arts</h2>
        <MoveTable moves={c.supers} caption="Gastam a barra de Super" />
      </section>

      <section className="block">
        <h2>Combos</h2>
        {c.combos.length === 0 ? (
          <div className="empty">
            <p><strong>Combos em breve.</strong> Enquanto isso, treine os especiais acima no Training Mode.</p>
          </div>
        ) : (
          <ul className="combos">{c.combos.map((combo) => <ComboRow key={combo.id} combo={combo} />)}</ul>
        )}
      </section>
    </article>
  );
}
