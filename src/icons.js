/**
 * Outline UI glyphs (originally Tabler), vendored as SVG in src/assets/icons.
 */
import book from "./assets/icons/book.svg?raw";
import home from "./assets/icons/home.svg?raw";
import maximize from "./assets/icons/maximize.svg?raw";
import minimize from "./assets/icons/minimize.svg?raw";
import chevronLeft from "./assets/icons/chevron-left.svg?raw";
import chevronRight from "./assets/icons/chevron-right.svg?raw";
import x from "./assets/icons/x.svg?raw";

/**
 * @param {string} svg
 * @param {number} size
 */
export function sizedIcon(svg, size = 22) {
  return svg
    .replace(/\swidth="[^"]*"/, ` width="${size}"`)
    .replace(/\sheight="[^"]*"/, ` height="${size}"`)
    .replace(/\sclass="[^"]*"/, ' class="ui-icon" aria-hidden="true"');
}

export const icons = {
  book: (size = 22) => sizedIcon(book, size),
  home: (size = 22) => sizedIcon(home, size),
  maximize: (size = 20) => sizedIcon(maximize, size),
  minimize: (size = 20) => sizedIcon(minimize, size),
  chevronLeft: (size = 28) => sizedIcon(chevronLeft, size),
  chevronRight: (size = 28) => sizedIcon(chevronRight, size),
  x: (size = 20) => sizedIcon(x, size),
};
