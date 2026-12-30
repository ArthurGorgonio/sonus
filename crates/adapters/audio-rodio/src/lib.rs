use ear_training::{AudioPlayerPort, TrainingError};
use music_theory::MidiNote;
use rodio::DeviceTrait;
use rodio::cpal::traits::HostTrait;
use rodio::source::{SineWave, Source};
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::time::Duration;

pub struct RodioAudioAdapter {
    _handle: MixerDeviceSink,
    player: Player,
}

impl RodioAudioAdapter {
    pub fn try_new() -> Result<Self, TrainingError> {
        let host = rodio::cpal::default_host();

        let server_device = host.output_devices().ok().and_then(|mut devices| {
            devices.find(|d| {
                d.description()
                    .map(|name| {
                        name.name().to_string().contains("PipeWire")
                            || name.name().to_string().contains("PulseAudio")
                    })
                    .unwrap_or(false)
            })
        });
        let device = server_device
            .or_else(|| host.default_output_device())
            .ok_or_else(|| TrainingError::Audio("Nenhum dispositivo de saída encontrado".into()))?;

        let handle: MixerDeviceSink = DeviceSinkBuilder::from_device(device)
            .map_err(|e| TrainingError::Audio(e.to_string()))?
            .open_stream()
            .map_err(|e| TrainingError::Audio(e.to_string()))?;

        let player: Player = Player::connect_new(handle.mixer());

        Ok(Self {
            _handle: handle,
            player,
        })
    }
}

impl AudioPlayerPort for RodioAudioAdapter {
    fn play_melodic_interval(
        &self,
        root: MidiNote,
        target: MidiNote,
        note_duration_ms: u64,
    ) -> Result<(), TrainingError> {
        let duration = Duration::from_millis(note_duration_ms);

        let source1 = SineWave::new(root.to_frequency())
            .take_duration(duration)
            .amplify(0.4);

        let source2 = SineWave::new(target.to_frequency())
            .take_duration(duration)
            .amplify(0.4);

        self.player.append(source1);
        self.player.append(source2);
        self.player.sleep_until_end();

        Ok(())
    }
}
