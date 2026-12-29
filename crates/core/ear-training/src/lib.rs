use music_theory::{Interval, MidiNote};
use rand::seq::IndexedRandom;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TrainingError {
    #[error("Erro no motor de áudio: {0}")]
    Audio(String),
    #[error("Nota fora do alcance MIDI válido")]
    OutOfRange,
}

// --- PORTS (Contracts) ---
pub trait AudioPlayerPort {
    fn play_melodic_interval(
        &self,
        root: MidiNote,
        target: MidiNote,
        note_duration_ms: u64,
    ) -> Result<(), TrainingError>;
}

// --- EXERCISES ---
#[derive(Debug, Clone)]
pub struct IntervalExercise {
    pub root: MidiNote,
    pub target: MidiNote,
    pub expected_interval: Interval,
}

#[derive(Debug, Clone)]
pub enum AnswerInput {
    MultipleChoice(Interval),
}

#[derive(Debug, PartialEq, Eq)]
pub struct EvaluationResult {
    pub is_correct: bool,
    pub expected: Interval,
}

// --- APPLICATION (Use Case) ---
pub struct IntervalTrainer<'a, A: AudioPlayerPort> {
    audio: &'a A,
}

impl<'a, A: AudioPlayerPort> IntervalTrainer<'a, A> {
    const C4: u8 = 60;
    const NOTE_DURATION: u64 = 2000;

    pub fn new(audio: &'a A) -> Self {
        Self { audio }
    }

    pub fn generate_exercise(&self) -> Result<IntervalExercise, TrainingError> {
        let mut rng = rand::rng();
        let interval: Interval = *Interval::ALL.choose(&mut rng).unwrap();
        let root: MidiNote = MidiNote::new(Self::C4).ok_or(TrainingError::OutOfRange)?;
        let target: MidiNote = root.transpose(interval).ok_or(TrainingError::OutOfRange)?;

        Ok(IntervalExercise {
            root,
            target,
            expected_interval: interval,
        })
    }

    pub fn play_exercise(&self, exercise: &IntervalExercise) -> Result<(), TrainingError> {
        self.audio
            .play_melodic_interval(exercise.root, exercise.target, Self::NOTE_DURATION)
    }

    pub fn evaluate(&self, exercise: &IntervalExercise, input: AnswerInput) -> EvaluationResult {
        let is_correct: bool = match input {
            AnswerInput::MultipleChoice(chosen) => chosen == exercise.expected_interval,
        };

        EvaluationResult {
            is_correct,
            expected: exercise.expected_interval,
        }
    }
}
