import { useApp } from '../state';
import { InputString } from '../components/InputString';
import { characters, allCombos } from '../data/characters';

export function Home() {
  const { go, learned } = useApp();
  const total = allCombos().length;
  return (
    <div className="page home">
      <section className="hero" aria-labelledby="hero-title">
        <div className="hero__input" aria-hidden="true">
          <InputString input="236P" large />
        </div>
        <h1 id="hero-title" className="hero__title">Treine o que importa.</h1>
        <p className="hero__lede">
          Ajuste seu controle, entenda como cada personagem funciona e pratique combos testados pela comunidade.
          Tudo offline, no seu ritmo.
        </p>
      </section>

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
          <span className="path__text">
            {learned.size > 0 ? `Você já aprendeu ${learned.size} de ${total} combos.` : `${total} combos para praticar, dos mais fáceis aos que gastam barra.`}
          </span>
        </button>
      </div>
    </div>
  );
}
