use audio_rodio::RodioAudioAdapter;
use ear_training::{AnswerInput, AudioPlayerPort, IntervalExercise, IntervalTrainer};
use music_theory::Interval;
use std::io::{self, Write};

const PERCENTAGE_SCALE: i32 = 100;

enum TrainerMode {
    Interval,
}

fn handle_user_input() -> io::Result<Option<String>> {
    let mut input = String::new();
    let input_bytes = io::stdin().read_line(&mut input)?;

    if input_bytes == 0 {
        return Ok(None);
    }

    Ok(Some(input.trim().to_string()))
}

fn session_summary(correct: i32, total: i32) {
    if total == 0 {
        println!("Fim do treino!\nNenhum exercício respondido.");
        return;
    }

    let acc: i32 = correct * PERCENTAGE_SCALE / total;
    println!(
        "Fim do treino!\nPontuação final: {}/{} ({}%) acertos.",
        correct, total, acc,
    );
}

fn choose_trainer() -> io::Result<Option<TrainerMode>> {
    println!("Escolha o modo de treino:");
    println!("[1] Intervalos");
    print!("Opção (padrão 1): ");
    let _ = io::stdout().flush();

    let Some(choice) = handle_user_input()? else {
        return Ok(None);
    };

    let mode: TrainerMode = match choice.as_str() {
        "1" | "" => TrainerMode::Interval,
        _ => {
            println!("Opção inválida, iniciando modo Intervalos.");
            TrainerMode::Interval
        }
    };

    Ok(Some(mode))
}

fn print_multiple_choice_menu() {
    for (idx, interval) in Interval::ALL.iter().enumerate() {
        println!("[{}] {}", idx + 1, interval.label_pt());
    }
}

fn run_interval_trainer_round<A: AudioPlayerPort>(
    trainer: &IntervalTrainer<'_, A>,
) -> Result<Option<bool>, Box<dyn std::error::Error>> {
    let exercise: IntervalExercise = trainer.generate_exercise()?;

    println!("Tocando o intervalo...");
    trainer.play_exercise(&exercise)?;
    print_multiple_choice_menu();

    loop {
        print!("\nQual foi o intervalo? (número, 'R' para repetir, 'Q' para sair): ");
        let _ = io::stdout().flush();

        let Some(choice_str) = handle_user_input()? else {
            return Ok(None);
        };

        if choice_str.eq_ignore_ascii_case("q") {
            return Ok(None);
        }

        if choice_str.eq_ignore_ascii_case("r") {
            println!("Repetindo o intervalo...");
            trainer.play_exercise(&exercise)?;
            continue;
        }

        if let Ok(choice) = choice_str.parse::<usize>()
            && let Some(&selected_interval) = Interval::ALL.get(choice.saturating_sub(1))
        {
            let result =
                trainer.evaluate(&exercise, AnswerInput::MultipleChoice(selected_interval));

            if result.is_correct {
                println!("Correto! É uma {}.", result.expected.label_pt());
            } else {
                println!("Errou. O intervalo era uma {}.", result.expected.label_pt());
            }
            return Ok(Some(result.is_correct));
        }
        println!("Opção inválida");
    }
}

fn run_session<A: AudioPlayerPort>(
    audio: &A,
    mode: TrainerMode,
) -> Result<(), Box<dyn std::error::Error>> {
    let trainer = match mode {
        TrainerMode::Interval => IntervalTrainer::new(audio),
    };

    let mut correct: i32 = 0;
    let mut total: i32 = 0;

    while let Some(is_correct) = run_interval_trainer_round(&trainer)? {
        total += 1;
        if is_correct {
            correct += 1;
        }

        println!("Pontuação: {}/{} acertos.", correct, total)
    }

    session_summary(correct, total);

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = RodioAudioAdapter::try_new()?;

    println!("=== Sonus (cli) ===");

    let Some(mode) = choose_trainer()? else {
        println!("\nEncerrando o programa!");
        return Ok(());
    };

    run_session(&audio, mode)?;

    Ok(())
}
