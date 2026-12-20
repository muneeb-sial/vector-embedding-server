// Usage: node scripts/load_test.js [count] [url]
// Fires `count` concurrent requests at /embed/batch and checks each gets its own embedding back.
const count = parseInt(process.argv[2] || "50", 10);
const base = process.argv[3] || "http://localhost:5000/embed/batch";

// AllMiniLML6V2 (fastembed default) truncates at 512 tokens, including [CLS]/[SEP].
// "hello" is a single token, so 500 repeats + the index suffix stays just under the limit.
const PAD = Array(500).fill("hello").join(" ");

async function one(i) {
  const text = `${PAD} ${i}`;
  const start = performance.now();
  const res = await fetch(`${base}?text=${encodeURIComponent(text)}`);
  const ms = performance.now() - start;
  if (!res.ok) return { i, ok: false, ms, err: `${res.status} ${await res.text()}` };
  const body = await res.json();
  const ok = body.text === text && body.embeddings?.length === 1 && body.embeddings[0].length > 0;
  return { i, ok, ms, dim: body.embeddings?.[0]?.length, err: ok ? null : "text/embedding mismatch" };
}

(async () => {
  // Warm-up single request (measures the lone-request latency ~ MAX_WAIT).
  const warm = await one(-1);
  console.log(`single request: ${warm.ok ? "ok" : "FAIL " + warm.err} in ${warm.ms.toFixed(1)} ms`);

  const t0 = performance.now();
  const results = await Promise.all(Array.from({ length: count }, (_, i) => one(i)));
  const total = performance.now() - t0;

  const failed = results.filter((r) => !r.ok);
  const lat = results.map((r) => r.ms).sort((a, b) => a - b);
  const pct = (p) => lat[Math.min(lat.length - 1, Math.floor((p / 100) * lat.length))].toFixed(1);

  console.log(`${count} concurrent requests in ${total.toFixed(1)} ms`);
  console.log(`ok: ${count - failed.length}, failed: ${failed.length}, dim: ${results[0].dim}`);
  console.log(`latency ms  p50=${pct(50)}  p95=${pct(95)}  max=${lat[lat.length - 1].toFixed(1)}`);
  failed.slice(0, 5).forEach((f) => console.log(`  #${f.i}: ${f.err}`));
  process.exit(failed.length ? 1 : 0);
})();
