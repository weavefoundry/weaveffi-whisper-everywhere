import { Observable, knownFolders, path } from '@nativescript/core'

// NativeScript's view of the shared native core.
//
// Imports the SAME `@weaveffi-whisper/core` package as the Node CLI and the
// React Native app. That package wraps the WeaveFFI-generated N-API addon
// (`weaveffi_whisper_*` C ABI → whisper.cpp). NativeScript's built-in N-API
// runtime loads the `.node` addon; the JS below is identical to the Node path.
import { Model, version, type Segment } from '@weaveffi-whisper/core'

export class HomeViewModel extends Observable {
  coreVersion = '(loading…)'
  modelPath = ''
  status = 'Idle'
  busy = false
  fullText = ''
  segments: Segment[] = []

  constructor() {
    super()
    try {
      this.set('coreVersion', version())
    } catch (e) {
      this.set('coreVersion', `error: ${String(e)}`)
    }
  }

  onTranscribe() {
    const model = (this.modelPath || '').trim()
    if (!model) {
      this.set('status', 'Set a ggml model path first')
      return
    }
    this.set('busy', true)
    this.set('status', 'Transcribing on-device…')
    this.set('fullText', '')
    this.set('segments', [])

    // The bundled clip ships in app/assets; resolve it to a real file path.
    const wav = path.join(knownFolders.currentApp().path, 'assets', 'jfk.wav')

    // Defer so the UI can paint the busy state before the CPU-bound call.
    setTimeout(() => {
      try {
        const m = Model.load(model)
        try {
          const t = m.transcribeFile(wav, 'en').toJSON()
          this.set('fullText', t.fullText)
          this.set('segments', t.segments)
          this.set(
            'status',
            `Done · ${t.language} · ${t.durationMs} ms · ${t.segments.length} segments`,
          )
        } finally {
          m.free()
        }
      } catch (e) {
        this.set('status', `Error: ${String(e)}`)
      } finally {
        this.set('busy', false)
      }
    }, 50)
  }
}
