// Usage: k6 run scripts/load_test.k6.js
//   k6 run -e URL=http://localhost:5000/embed/batch -e VUS=50 -e DURATION=30s scripts/load_test.k6.js
// Hits /embed/batch with a max-length text and checks each response carries its own embedding.
import http from "k6/http";
import { check } from "k6";

const URL = __ENV.URL || "http://localhost:5000/embed/batch";

export const options = {
  scenarios: {
    load: {
      executor: "constant-vus",
      vus: parseInt(__ENV.VUS || "50", 10),
      duration: __ENV.DURATION || "30s",
    },
  },
};

// AllMiniLML6V2 (fastembed default) truncates at 512 tokens, including [CLS]/[SEP].
// "hello" is a single token, so 500 repeats + the suffix stays just under the limit.
const PAD = Array(500).fill("hello").join(" ");

export default function () {
  const text = `${PAD} ${__VU}-${__ITER}`;
  const res = http.get(`${URL}?text=${encodeURIComponent(text)}`);

  check(res, {
    "status 200": (r) => r.status === 200,
    "own text returned": (r) => r.status === 200 && r.json("text") === text,
    "one non-empty embedding": (r) => {
      if (r.status !== 200) return false;
      const e = r.json("embeddings");
      return Array.isArray(e) && e.length === 1 && e[0].length > 0;
    },
  });
}
