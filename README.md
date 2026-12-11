# Queueing Systems, Volume II: Computer Applications — study guide

An independent companion to Leonard Kleinrock’s **1976 Computer Applications volume** (Wiley, ISBN 9780471491118). The [publisher’s volume record](https://www.wiley.com/en-ie/queueing-systems-volume-2-computer-applications-p-9780471491118) identifies the edition. The [printed contents and body](https://djvu.online/file/FBEJhQ3t6pCzZ) identify the six chapters and sections; the original book also prints a separate outline for Volume I, which is not included here. The notes, figures, examples and questions are original; this repository's [license](LICENSE) does not apply to the book.

Open [Start here](start.md) or the [chapter index](CHAPTERS.md). For the searchable reader, run `python3 -m http.server 8000` and open [localhost:8000](http://localhost:8000/). The reader uses pinned CDN scripts; raw notes and runnable examples are independent of them. GitHub Pages is not enabled by this guide.

Run with Python 3.10+ and stable Rust (edition 2021), without third-party packages:

```sh
python3 -m unittest discover -s tests -v
out=$(mktemp -d)
for lab in round_robin capacity; do
  python3 "examples/python/$lab.py" || exit 1
  rustc --edition=2021 --test "examples/rust/$lab.rs" -o "$out/$lab-test" &&
    "$out/$lab-test" || exit 1
  rustc --edition=2021 "examples/rust/$lab.rs" -o "$out/$lab" &&
    "$out/$lab" || exit 1
done
```
