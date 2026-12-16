use sf6_core::quiz::{Level, QUESTIONS, level_from_answers};

#[test]
fn tres_perguntas_com_tres_respostas() {
    assert_eq!(QUESTIONS.len(), 3);
    assert_eq!(QUESTIONS[0].text, "Há quanto tempo você joga jogos de luta?");
    assert_eq!(QUESTIONS[0].answers, ["Estou começando", "Alguns meses", "Anos"]);
    assert_eq!(QUESTIONS[1].text, "Você já faz combos de 3 golpes ou mais?");
    assert_eq!(QUESTIONS[1].answers, ["Ainda não", "No treino", "Em partida"]);
    assert_eq!(QUESTIONS[2].text, "Você já cancela um golpe num especial?");
    assert_eq!(QUESTIONS[2].answers, ["Não sei o que é", "Às vezes", "Sempre"]);
}

#[test]
fn faixas_do_nivel() {
    assert_eq!(level_from_answers(&[0, 0, 1]), Level::Iniciante);
    assert_eq!(level_from_answers(&[1, 1, 0]), Level::Intermediario);
    assert_eq!(level_from_answers(&[2, 1, 1]), Level::Intermediario);
    assert_eq!(level_from_answers(&[2, 2, 1]), Level::Avancado);
    assert_eq!(level_from_answers(&[9, 9, 9]), Level::Avancado);
    assert_eq!(level_from_answers(&[9, 0, 0]), Level::Intermediario);
}

#[test]
fn nivel_tem_nome_e_dificuldade() {
    assert_eq!(
        [Level::Iniciante, Level::Intermediario, Level::Avancado].map(Level::label),
        ["Iniciante", "Intermediário", "Avançado"]
    );
    assert_eq!([Level::Iniciante, Level::Intermediario, Level::Avancado].map(Level::difficulty), [1, 2, 3]);
}
