//! Como deixar o Modo de Treinamento do Street Fighter 6 para treinar cada combo na situação dele.
//!
//! Nomes em português: manual oficial da Capcom em pt-BR (Configurações de Gravação, Configurações Básicas,
//! Configurações de Atalho, Configurações do Treino Simples). O manual não traz as opções do boneco: entre aspas
//! vai o nome em inglês que os guias da comunidade usam, e o que não tem fonte fica sem aspas.
use crate::data::{Combo, Situation};
use crate::input::combo::{Link, Loosely, Step};

/// Uma opção do menu e como deixá-la.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub option: &'static str,
    pub how: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setup {
    /// Boneco previsível: só a execução importa.
    pub learn: Vec<Setting>,
    /// Boneco que muda: treina a decisão, como na luta.
    pub real: Vec<Setting>,
    /// O que fazer nessa segunda parte.
    pub goal: &'static str,
    /// O que o app não vê e muda a conta.
    pub caveat: Option<&'static str>,
}

fn set(option: &'static str, how: impl Into<String>) -> Setting {
    Setting { option, how: how.into() }
}

/// O que o combo gasta e quanto custa, só com o que ele usa.
fn bars(steps: &[Step]) -> Option<String> {
    let mut costs: Vec<&str> = Vec::new();
    let mut supers = false;
    for (i, s) in steps.iter().enumerate() {
        let cost = match &s.loosely {
            Some(Loosely::DriveRush) if s.label == "DRC" || (i > 0 && s.link == Link::Cancel) => {
                "Drive Rush cancelando um golpe gasta 3 barras"
            }
            Some(Loosely::DriveRush) => "Drive Rush saindo do Parry gasta 1 barra",
            Some(Loosely::DriveImpact) => "Drive Impact gasta 1 barra",
            Some(Loosely::Super(_)) => {
                supers = true;
                continue;
            }
            None if s.is_special() && matches!(s.buttons.as_str(), "PP" | "KK") => "especial OD gasta 2 barras",
            _ => {
                supers |= s.label.starts_with("SA") || s.label == "CA";
                continue;
            }
        };
        if !costs.contains(&cost) {
            costs.push(cost);
        }
    }
    let costs = costs.join("; ");
    match (costs.is_empty(), supers) {
        (true, false) => None,
        (true, true) => Some(
            "Super sempre cheia (\"SA Gauge Recovery\" em \"Always Fixed\"), para repetir sem esperar encher.".into(),
        ),
        (false, false) => Some(format!("Drive sempre cheia (\"Drive Gauge Recovery\" em \"Always Fixed\"). {costs}.")),
        (false, true) => {
            Some(format!("Drive e Super sempre cheias (\"Gauge Recovery\" em \"Always Fixed\"). {costs}."))
        }
    }
}

/// A montagem do treino para este combo. `steps` são os passos dele, já com o lutador.
pub fn training_setup(combo: &Combo, steps: &[Step]) -> Setup {
    let situation = combo.situation.unwrap_or(Situation::Confirmacao);
    // PC e CH valem para o golpe que abre o combo, mesmo depois de um especial que absorve (22KK, PC 5MK)
    let asks = |what: &str| steps.iter().take(3).any(|s| s.label == what);
    let impact = steps.iter().find(|s| s.label != "PC").is_some_and(|s| s.loosely == Some(Loosely::DriveImpact));
    let punish = asks("PC");
    let counter = asks("CH") || (situation == Situation::Counter && !punish);
    let spent = bars(steps);

    let mut learn = Vec::new();
    match situation {
        Situation::Canto => learn.push(set(
            "Posição ao reiniciar",
            "No canto (\"Reset Position\"), para toda tentativa já começar com o rival encurralado.",
        )),
        Situation::Pulo => learn.push(set("Distância", "A um pulo do boneco, para o golpe acertar já na descida.")),
        _ => {}
    }
    learn.push(match situation {
        Situation::AntiAereo => {
            set("Ação do boneco", "Pulando. Se ele pular no lugar, grave um pulo para a frente, em sua direção.")
        }
        _ => set("Ação do boneco", "Em pé. Quando sair, repita com ele agachado: há golpe que só pega em pé."),
    });
    learn.push(if impact && situation == Situation::Canto {
        set(
            "Guarda",
            "Defender tudo (\"Guard All\"): perto da parede, o Drive Impact defendido também joga o rival nela.",
        )
    } else {
        set(
            "Guarda",
            "Defender a partir do segundo golpe (\"Guard After 2nd Hit\"). Se o combo cair, o boneco defende e você vê onde.",
        )
    });
    learn.push(set(
        "Counter",
        if punish {
            "Sempre Punish Counter (\"Always Punish Counter\"): sem isso, o golpe que abre este combo não deixa tempo para o resto."
        } else if counter {
            "Sempre Counter Hit: sem isso, o golpe que abre este combo não deixa tempo para o resto."
        } else {
            "Normal. Com Counter ligado, o combo parece mais fácil do que é."
        },
    ));
    if let Some(how) = &spent {
        learn.push(set("Barras", how.clone()));
    }

    let mut real = Vec::new();
    let (goal, caveat) = match situation {
        Situation::Confirmacao => {
            real.push(set("Guarda", "Aleatória (\"Random\")."));
            (
                "Comece sempre igual e só termine o combo quando o primeiro golpe acertar. Se o boneco defender, pare.",
                Some(
                    "O app lê seus comandos, não a tela: quando o boneco defende e você para, ele conta erro. Nesta parte, confie no contador do jogo.",
                ),
            )
        }
        Situation::Punicao if impact => {
            real.push(set(
                "Gravação",
                "Em Configurações de Gravação, grave um golpe pesado do boneco numa sequência e só andar na outra. Ligue as duas no Replay.",
            ));
            real.push(set("Counter", "Normal: acertar o boneco no meio do golpe já conta como Counter sozinho."));
            ("Solte o Drive Impact só quando vier o golpe pesado e faça o combo quando ele cair de joelhos.", None)
        }
        Situation::Punicao => {
            real.push(set(
                "Gravação",
                "Em Configurações de Gravação, grave o golpe que você quer punir (um Shoryuken, por exemplo) numa sequência e um golpe seguro na outra. Ligue as duas no Replay.",
            ));
            real.push(set(
                "Counter",
                "Normal: acertar a recuperação de um golpe já conta como Punish Counter sozinho.",
            ));
            ("Defenda e puna só o golpe inseguro. Quando vier o seguro, continue defendendo.", None)
        }
        Situation::AntiAereo => {
            real.push(set(
                "Gravação",
                "Em Configurações de Gravação, grave três sequências: pulo para a frente, andar para a frente e um golpe baixo. Ligue as três no Replay.",
            ));
            real.push(set("Counter", "Normal."));
            ("Só responda ao pulo. Se toda sequência tiver pulo, você treina o ritmo, não a reação.", None)
        }
        Situation::Counter => {
            real.push(set("Counter", "Aleatório (\"Random\"), para vir ora normal, ora Counter."));
            real.push(set(
                "Reação do boneco",
                "Um golpe leve logo depois de defender (\"Reversal Settings\"), como quem aperta botão na sua pressão.",
            ));
            (
                "Faça este combo só quando o aviso de Counter aparecer; no golpe normal, use uma rota mais simples.",
                Some(
                    "O app lê seus comandos, não a tela: a rota simples aparece como erro. Nesta parte, confie no contador do jogo.",
                ),
            )
        }
        Situation::Canto | Situation::Parede => {
            real.push(set("Posição ao reiniciar", "No outro canto: o combo precisa sair dos dois lados da tela."));
            if !impact {
                real.push(set("Guarda", "Aleatória (\"Random\")."));
            }
            ("Alterne os cantos e, quando o boneco defender, volte a pressionar em vez de insistir no combo.", None)
        }
        Situation::Pulo => {
            real.push(set("Guarda", "Aleatória (\"Random\")."));
            real.push(set("Ação do boneco", "Alterne em pé e agachado: a altura muda quando o golpe acerta."));
            ("Varie a distância do pulo. Se o golpe pegar alto demais, o combo não encaixa: aperte mais tarde.", None)
        }
    };
    if spent.is_some() {
        real.push(set("Barras", "Normais, para sentir quanto sobra depois do combo."));
    }
    Setup { learn, real, goal, caveat }
}
