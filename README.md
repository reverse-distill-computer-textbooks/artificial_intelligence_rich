# Artificial Intelligence: Rich and Knight

Independent study notes for Elaine Rich and Kevin Knight's **second edition** of *Artificial Intelligence* (McGraw-Hill, 1991). The notes follow the international-edition print contents held by the University of Blida 1. The section sequence of Elaine Rich's 1983 first edition could not be verified, so this is an explicitly labeled second-edition guide. It is not the Rich, Knight, and Nair third edition.

Start at the [chapter index](CHAPTERS.md), or run `python3 -m http.server 8000` from the repository root and open `http://localhost:8000` for the searchable reader. Markdown and code are self-contained; the reader uses public CDN copies of its rendering libraries.

## Three reading paths

- **Problems and search:** Specify a state, a goal, and legal transitions before comparing an algorithm's time or memory usage.
- **Knowledge representation:** Identify what the representation makes explicit and what conclusions remain undecidable, unrepresented, or revisable.
- **Advanced topics:** Compare planning, language, learning, and perception as distinct problems rather than competing definitions of intelligence.

![Map coloring decision process](diagrams/color.svg)

In the [Python and Rust lab](examples.md), a region with just one remaining color is examined before one with three. That choice changes the order of search but not which full assignments are legal. Compare the optimized solver with the deliberately slow enumeration oracle before extrapolating from timing.

See the [edition and sources](REFERENCES.md). The explanations and lab are original; the book's contents, figures, and exercise sets are not reproduced.
