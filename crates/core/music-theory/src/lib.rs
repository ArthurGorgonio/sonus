#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MidiNote(pub u8);

impl MidiNote {
    pub const A4: u8 = 69;
    pub const A4_FREQUENCY_HZ: f32 = 440.0;
    pub const SEMITONES_PER_OCTAVE: f32 = 12.0;

    pub fn new(note: u8) -> Option<Self> {
        if note <= 127 { Some(Self(note)) } else { None }
    }

    pub fn to_frequency(self) -> f32 {
        let semitones_from_a4 = f32::from(self.0) - f32::from(Self::A4);
        Self::A4_FREQUENCY_HZ * 2.0_f32.powf(semitones_from_a4 / Self::SEMITONES_PER_OCTAVE)
    }

    pub fn transpose(&self, interval: Interval) -> Option<Self> {
        Self::new(self.0.saturating_add(interval.semitones()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interval {
    MinorSecond,
    MajorSecond,
    MinorThird,
    MajorThird,
    PerfectFourth,
    Tritone,
    PerfectFifth,
    MinorSixth,
    MajorSixth,
    MinorSeventh,
    MajorSeventh,
    Octave,
}

impl Interval {
    pub const ALL: [Interval; 12] = [
        Self::MinorSecond,
        Self::MajorSecond,
        Self::MinorThird,
        Self::MajorThird,
        Self::PerfectFourth,
        Self::Tritone,
        Self::PerfectFifth,
        Self::MinorSixth,
        Self::MajorSixth,
        Self::MinorSeventh,
        Self::MajorSeventh,
        Self::Octave,
    ];

    pub fn semitones(&self) -> u8 {
        match self {
            Self::MinorSecond => 1,
            Self::MajorSecond => 2,
            Self::MinorThird => 3,
            Self::MajorThird => 4,
            Self::PerfectFourth => 5,
            Self::Tritone => 6,
            Self::PerfectFifth => 7,
            Self::MinorSixth => 8,
            Self::MajorSixth => 9,
            Self::MinorSeventh => 10,
            Self::MajorSeventh => 11,
            Self::Octave => 12,
        }
    }

    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::MinorSecond => "2ª Menor",
            Self::MajorSecond => "2ª Maior",
            Self::MinorThird => "3ª Menor",
            Self::MajorThird => "3ª Maior",
            Self::PerfectFourth => "4ª Justa",
            Self::Tritone => "Trítono",
            Self::PerfectFifth => "5ª Justa",
            Self::MinorSixth => "6ª Menor",
            Self::MajorSixth => "6ª Maior",
            Self::MinorSeventh => "7ª Menor",
            Self::MajorSeventh => "7ª Maior",
            Self::Octave => "8ª Justa",
        }
    }
}
