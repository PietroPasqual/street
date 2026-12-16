import { useApp } from '../state';
import { InputString } from '../components/InputString';
import { characters, allCombos, getCharacter } from '../data/characters';

/** Os quatro apertos do Hadoken, acesos um por um como no jogo. */
const SEQUENCE = ['2', '3', '6', 'P'];

export function Home() {
  const { go, learned, progress } = useApp();
  const combos = allCombos();
  const total = combos.length;
  // conta só ids que ainda existem (um combo renomeado não infla o número)
  const done = combos.filter((c) => learned.has(c.id)).length;
  const last = progress.lastCharacter ? getCharacter(progress.lastCharacter) : undefined;

  return (
    <div className="page home">
      <div className="home__top">
        <section className="hero" aria-labelledby="hero-title">
          <div className="hero__seq" aria-hidden="true">
            {SEQUENCE.map((s, i) => (
              <span key={s} className="hero__step" style={{ '--i': i } as React.CSSProperties}>
                <InputString input={s} large />
              </span>
            ))}
          </div>
          <h1 id="hero-title" className="hero__title">Treine o que importa.</h1>
          <p className="hero__lede">
            Ajuste seu controle, entenda como cada personagem funciona e pratique combos testados pela comunidade.
            Tudo offline, no seu ritmo.
          </p>
        </section>

        <section className="progress" aria-labelledby="progress-title">
          <h2 id="progress-title" className="progress__title">Seu progresso</h2>
          <p className="progress__count"><strong>{done}</strong> de {total} combos aprendidos</p>
          <div
            className="meter"
            role="progressbar"
            aria-label="Combos aprendidos"
            aria-valuemin={0}
            aria-valuemax={total}
            aria-valuenow={done}
          >
            <span className="meter__fill" style={{ width: `${total ? (done / total) * 100 : 0}%` }} />
          </div>
          {last ? (
            <button
              type="button"
              className="btn btn--primary continue"
              style={{ '--accent': last.color } as React.CSSProperties}
              onClick={() => go('personagem', last.id)}
            >
              Continuar com {last.name}
            </button>
          ) : (
            <p className="progress__hint">Abra um personagem e ele aparece aqui para você voltar direto.</p>
          )}
        </section>
      </div>

      <div className="paths">
        <button type="button" className="path" onClick={() => go('controles')}>
          <span className="path__title">Configurar meu controle</span>
          <span className="path__text">Teclado, controle ou hitbox: layout de botões e ajustes recomendados.</span>
        </button>
        <button type="button" className="path" onClick={() => go('personagens')}>
          <span className="path__title">Escolher personagem</span>
          <span className="path__text">{characters.length} lutadores com golpes especiais, pontos fortes e plano de jogo.</span>
        </button>
        <button type="button" className="path path--strong" onClick={() => go('combos')}>
          <span className="path__title">Treinar combos</span>
          <span className="path__text">{total} combos para praticar, dos mais fáceis aos que gastam barra.</span>
        </button>
      </div>
    </div>
  );
}
