const MAX_VOICES = 6;
const FLOOR = 0.0001;

export interface Tone {
  readonly wave: "sine" | "triangle";
  readonly from: number;
  readonly to: number;
}

export interface Texture {
  readonly band: number;
  readonly q: number;
}

export interface Voice {
  readonly source: Tone | Texture;
  readonly length: number;
  readonly gain: number;
  readonly delay: number;
}

export class Synth {
  private readonly output: GainNode;
  private readonly compressor: DynamicsCompressorNode;
  private readonly active = new Set<AudioScheduledSourceNode>();
  private noiseBuffer?: AudioBuffer;

  constructor(private readonly context: AudioContext) {
    this.output = context.createGain();
    this.output.gain.value = 0;
    this.compressor = context.createDynamicsCompressor();
    this.compressor.threshold.value = -15;
    this.compressor.ratio.value = 4;
    this.compressor.attack.value = 0.003;
    this.compressor.release.value = 0.08;
    this.output.connect(this.compressor).connect(context.destination);
  }

  get running(): boolean {
    return this.context.state === "running";
  }

  resume(): Promise<void> {
    return this.context.resume();
  }

  setEnabled(enabled: boolean): void {
    this.output.gain.setValueAtTime(enabled ? 0.65 : 0, this.context.currentTime);
    if (!enabled) {
      for (const source of this.active) source.stop();
    }
  }

  play(voices: readonly Voice[]): boolean {
    if (!this.running || this.active.size + voices.length > MAX_VOICES) return false;

    const start = this.context.currentTime + 0.006;
    for (const voice of voices) this.playVoice(voice, start + voice.delay);
    return true;
  }

  private playVoice(voice: Voice, start: number): void {
    const { source, length, gain } = voice;
    const context = this.context;
    const end = start + length;
    const envelope = context.createGain();
    envelope.gain.setValueAtTime(FLOOR, start);
    envelope.gain.linearRampToValueAtTime(gain, start + Math.min(length * 0.18, 0.014));
    envelope.gain.exponentialRampToValueAtTime(FLOOR, end);
    envelope.connect(this.output);

    let node: OscillatorNode | AudioBufferSourceNode;
    let filter: BiquadFilterNode | undefined;
    let offset = 0;

    if ("wave" in source) {
      const oscillator = context.createOscillator();
      oscillator.type = source.wave;
      oscillator.frequency.setValueAtTime(source.from, start);
      oscillator.frequency.exponentialRampToValueAtTime(source.to, end);
      oscillator.connect(envelope);
      node = oscillator;
    } else {
      const noise = context.createBufferSource();
      noise.buffer = this.noiseBuffer ??= this.createNoise();
      offset = Math.random() * (noise.buffer.duration - length);
      filter = context.createBiquadFilter();
      filter.type = "bandpass";
      filter.frequency.value = source.band;
      filter.Q.value = source.q;
      noise.connect(filter).connect(envelope);
      node = noise;
    }

    node.onended = () => {
      this.active.delete(node);
      node.disconnect();
      filter?.disconnect();
      envelope.disconnect();
      node.onended = null;
    };
    this.active.add(node);
    if ("buffer" in node) node.start(start, offset);
    else node.start(start);
    node.stop(end);
  }

  private createNoise(): AudioBuffer {
    const buffer = this.context.createBuffer(1, this.context.sampleRate, this.context.sampleRate);
    const noise = buffer.getChannelData(0);
    for (let sample = 0; sample < noise.length; sample++) noise[sample] = Math.random() * 2 - 1;
    return buffer;
  }
}
