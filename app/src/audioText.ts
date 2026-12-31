/** A tempo and time signature in a few words, e.g. "72 BPM, 6/8". A missing one is left out; with
 * neither it's empty. */
export function audioText(tempo: number | null, timeSignature: string | null): string {
  const tempoText = tempo !== null && `${Number(tempo.toFixed(2))} BPM`;
  return [tempoText, timeSignature].filter(Boolean).join(", ");
}
