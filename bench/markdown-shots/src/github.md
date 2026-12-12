<p align="center"><img src="../../../examples/gallery/assets/mark.png" alt="Mark" width="72"></p>
<h1 align="center">GitHub's Markdown</h1>
<p align="center"><b>What a README writes</b>, read as github.com shows it.<br>Press <kbd>Ctrl</kbd>+<kbd>F</kbd> to find.</p>

Setext heading
--------------

> [!NOTE]
> Useful information, with *emphasis* and `code`.

> [!TIP]
> A better way to do it.

> [!IMPORTANT]
> What a reader must know.

> [!WARNING]
> - Urgent, as a list
> - in the alert

> [!CAUTION]
> What could go wrong.

> A quote
> > and one inside it, with a lazy
line.

1. First, with a paragraph after it

   and a block of code in the item:

   ```rust
   fn main() {}
   ```
   > A quote in the item.

   > [!TIP]
   > An alert in the item.
1. Second
   - nested
     - [x] done
     - [ ] open

Footnotes[^why] and links: [by reference][docs], www.example.com, me@example.com, :tada: :rocket: &copy; 2026.

Emphasis needs both ends: 2 ** 3 ** 4, snake_case_name, **bold**, ~struck~, ``a ` in code``.

[^why]: Numbered by where they are first referred to.

[docs]: https://example.com/docs

<img src="../../../examples/gallery/assets/mark.png" alt="one" width="32"> <img src="../../../examples/gallery/assets/hills.png" alt="two" height="32"> ![three](https://example.com/badge.svg)

<table>
<tr><th>Writes</th><th>Shows</th></tr>
<tr><td>H<sub>2</sub>O, x<sup>2</sup></td><td><mark>highlighted</mark></td></tr>
<tr><td>

- Markdown
- in a cell

</td><td><img src="../../../examples/gallery/assets/mark.png" width="24"><br>a picture</td></tr>
</table>

- loose

- list

<details>
<summary>More, folded on GitHub</summary>

Shown here.

</details>
