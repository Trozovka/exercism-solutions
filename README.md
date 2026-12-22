# Exercism solutions

My own solutions to [Exercism](https://exercism.org) exercises. By John Winsome Munar, Master Mariner. [captainmunar.com](https://captainmunar.com)

Keywords: Exercism, Rust, Kotlin, Dart, practice exercises, solutions.

- Languages: Rust so far. Kotlin and Dart are planned.
- Layout: `solutions/<language>/<exercise>/<iteration>/`. Iteration 1 is the first version I submitted, 2 the next one.
- Only the solution files are here (for Rust, `src/lib.rs`). The tests and the project files belong to Exercism and are not copied.

## Run the tests

1. Get the exercise with the Exercism CLI, for example `exercism download --track=rust --exercise=leap`.
2. Put the solution file from this repository over the one in the downloaded folder.
3. Run the tests there: `cargo test -- --include-ignored` (Rust), `./gradlew test` (Kotlin), `dart pub get` then `dart test --run-skipped` (Dart).

## Sync

Exercism's GitHub syncer opens a pull request for each submitted iteration. The workflow in `.github/workflows` merges these every 30 minutes. Nothing under `solutions/` is edited by hand.
