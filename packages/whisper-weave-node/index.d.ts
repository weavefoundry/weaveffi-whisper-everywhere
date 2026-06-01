export interface Segment {
  startMs: number;
  endMs: number;
  text: string;
}

export interface TranscriptJSON {
  language: string;
  fullText: string;
  durationMs: number;
  segments: Segment[];
}

export interface ModelInfo {
  path: string;
  multilingual: boolean;
  vocab_size: number;
  audio_ctx: number;
}

export class Transcript {
  get language(): string;
  get fullText(): string;
  get durationMs(): number;
  get segmentCount(): number;
  segment(index: number): Segment;
  get segments(): Segment[];
  toJSON(): TranscriptJSON;
  free(): void;
}

export class Model {
  static load(modelPath: string): Model;
  info(): ModelInfo;
  transcribeFile(wavPath: string, language?: string | null): Transcript;
  free(): void;
}

export function version(): string;
