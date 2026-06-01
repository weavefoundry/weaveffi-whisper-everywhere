import { StatusBar } from 'expo-status-bar';
import { useEffect, useState } from 'react';
import {
  ActivityIndicator,
  FlatList,
  Pressable,
  StyleSheet,
  Text,
  TextInput,
  View,
} from 'react-native';
import { Asset } from 'expo-asset';

import { coreVersion, transcribeFile, type TranscriptJSON } from './src/whisper';

export default function App() {
  const [version, setVersion] = useState('(loading…)');
  const [modelPath, setModelPath] = useState('');
  const [status, setStatus] = useState('Idle');
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<TranscriptJSON | null>(null);

  useEffect(() => {
    try {
      setVersion(coreVersion());
    } catch (e) {
      setVersion(`error: ${String(e)}`);
    }
  }, []);

  async function onTranscribe() {
    if (!modelPath.trim()) {
      setStatus('Set a ggml model path first');
      return;
    }
    setBusy(true);
    setStatus('Transcribing on-device…');
    setResult(null);
    try {
      // Resolve the bundled sample clip to a real on-device file path.
      const asset = Asset.fromModule(require('./assets/jfk.wav'));
      await asset.downloadAsync();
      const wavPath = (asset.localUri ?? asset.uri).replace('file://', '');

      const t = transcribeFile(modelPath.trim(), wavPath, 'en');
      setResult(t);
      setStatus(
        `Done · ${t.language} · ${t.durationMs} ms · ${t.segments.length} segments`,
      );
    } catch (e) {
      setStatus(`Error: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  }

  return (
    <View style={styles.container}>
      <Text style={styles.title}>whisper · React Native</Text>
      <Text style={styles.subtitle}>react-native-node-api → N-API → C ABI → whisper.cpp</Text>

      <View style={styles.card}>
        <Text style={styles.cardLabel}>Native core</Text>
        <Text style={styles.mono}>{version}</Text>
      </View>

      <TextInput
        style={styles.input}
        placeholder="/abs/path/to/models/ggml-tiny.en.bin"
        placeholderTextColor="#888"
        autoCapitalize="none"
        autoCorrect={false}
        value={modelPath}
        onChangeText={setModelPath}
      />

      <Pressable
        style={[styles.button, busy && styles.buttonDisabled]}
        onPress={onTranscribe}
        disabled={busy}
      >
        {busy ? (
          <ActivityIndicator color="#fff" />
        ) : (
          <Text style={styles.buttonText}>Transcribe bundled jfk.wav</Text>
        )}
      </Pressable>

      <Text style={styles.status}>{status}</Text>

      {result && (
        <>
          <Text style={styles.full}>{result.fullText}</Text>
          <FlatList
            style={styles.list}
            data={result.segments}
            keyExtractor={(_, i) => String(i)}
            renderItem={({ item }) => (
              <View style={styles.segment}>
                <Text style={styles.ts}>
                  {item.startMs}–{item.endMs} ms
                </Text>
                <Text style={styles.segText}>{item.text}</Text>
              </View>
            )}
          />
        </>
      )}

      <StatusBar style="light" />
    </View>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: '#15151f', padding: 20, paddingTop: 64 },
  title: { color: '#fff', fontSize: 24, fontWeight: '700' },
  subtitle: { color: '#9b8cff', fontSize: 12, marginBottom: 16 },
  card: { backgroundColor: '#22222e', borderRadius: 12, padding: 14, marginBottom: 16 },
  cardLabel: { color: '#888', fontSize: 11, textTransform: 'uppercase' },
  mono: { color: '#d7d7e0', fontFamily: 'Courier', marginTop: 4 },
  input: {
    backgroundColor: '#22222e',
    color: '#fff',
    borderRadius: 10,
    padding: 12,
    marginBottom: 12,
  },
  button: { backgroundColor: '#6C5CE7', borderRadius: 10, padding: 14, alignItems: 'center' },
  buttonDisabled: { opacity: 0.6 },
  buttonText: { color: '#fff', fontWeight: '600' },
  status: { color: '#9aa', fontSize: 12, marginTop: 10 },
  full: { color: '#fff', fontSize: 16, marginTop: 16, marginBottom: 8 },
  list: { flex: 1, marginTop: 8 },
  segment: { paddingVertical: 8, borderBottomColor: '#2c2c3a', borderBottomWidth: 1 },
  ts: { color: '#6C5CE7', fontSize: 11 },
  segText: { color: '#e7e7ee', fontSize: 14 },
});
