/**
 * Tabler Icons (outline) — https://tabler.io/icons
 * Vendored under src/assets/icons from @tabler/icons.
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
export function tablerIcon(svg, size = 22) {
  return svg
    .replace(/\swidth="[^"]*"/, ` width="${size}"`)
    .replace(/\sheight="[^"]*"/, ` height="${size}"`)
    .replace(/\sclass="[^"]*"/, ' class="tabler-icon" aria-hidden="true"');
}

export const icons = {
  book: (size = 22) => tablerIcon(book, size),
  home: (size = 22) => tablerIcon(home, size),
  maximize: (size = 20) => tablerIcon(maximize, size),
  minimize: (size = 20) => tablerIcon(minimize, size),
  chevronLeft: (size = 28) => tablerIcon(chevronLeft, size),
  chevronRight: (size = 28) => tablerIcon(chevronRight, size),
  x: (size = 20) => tablerIcon(x, size),
};
