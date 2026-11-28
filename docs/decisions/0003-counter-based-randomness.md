# 0003: Counter-based randomness

**Decision:** Each random number is a pure function of (seed, decision, subject, tick).
The decision and its subject, such as "does scrubber unit 2 fail?", select a ChaCha8
stream; the tick selects the position in that stream.

**Why:** With one sequential generator, every outcome depends on how many numbers were
drawn before it, so adding any random process reshuffles every existing outcome. With
counter-based draws:

- the world holds no generator state and stays plain data;
- new random processes leave existing outcomes unchanged; and
- two scenarios run with the same seed see the same luck, so batch comparisons of designs
  isolate the effect of the design (common random numbers).

**Cost:** each draw re-keys the generator. A 1,000-voyage batch makes about 55 million
draws and takes about 16 CPU-seconds (1.6 s on 11 cores), so even if draws took all the
run time, they would cost under 0.3 µs each.
