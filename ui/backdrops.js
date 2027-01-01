// What lies behind the previews, to judge transparency, blur and grain. Drawings of a few hundred bytes, so that they
// weigh nothing and stay sharp at any size.

import { say } from './language.js';

const svg = (inside) => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1000" preserveAspectRatio="xMidYMid slice">${inside}</svg>`)}")`;
const sky = (...colors) => `<linearGradient id="s" x2="0" y2="1">${colors.map((c, i) => `<stop offset="${i / (colors.length - 1)}" stop-color="${c}"/>`).join('')}</linearGradient><path fill="url(#s)" d="M0 0h1600v1000H0z"/>`;
/** A shape repeated across, each as wide as `w`. */
const tile = (w, h, inside, area) => `<pattern id="p" width="${w}" height="${h}" patternUnits="userSpaceOnUse">${inside}</pattern><path fill="url(#p)" d="${area}"/>`;

/** By name: its label and the CSS picture. The first is what people see until they choose. */
export const BACKDROPS = {
  hills: [say('Hills'), svg(`${sky('#5aa9e6', '#ffd9a0')}<circle cx="1150" cy="330" r="90" fill="#fff3c4"/><path fill="#8fb8a8" d="M0 560 260 380l240 170 280-240 330 260 230-150 260 170v440H0z"/><path fill="#4f8f6b" d="M0 690q260-170 560-40t560-30 480 10v370H0z"/><path fill="#2f6b4a" d="M0 820q340-130 720-30t880-60v270H0z"/><path fill="#173f2c" d="m210 830 45-130 45 130zM330 850l35-100 35 100zM1240 830l50-150 50 150zM1370 820l35-100 35 100z"/>`)],
  sea: [say('Sea at night'), svg(`${sky('#0b1430', '#28457a', '#c46b8a')}<circle cx="420" cy="260" r="80" fill="#fff"/><path fill="#fff" d="M700 120h5v5h-5zM950 220h6v6h-6zM1200 90h5v5h-5zM1380 300h6v6h-6zM180 420h5v5h-5zM820 380h5v5h-5z"/>${tile(200, 60, '<path d="M0 30q50-40 100 0t100 0" fill="none" stroke="#9fd0ff" stroke-width="9"/>', 'M0 560h1600v440H0z')}<path fill="#0f2f5c" fill-opacity=".55" d="M0 560h1600v440H0z"/>`)],
  city: [say('City'), svg(`${sky('#ff9966', '#7a3b8f', '#1d1b3a')}<path fill="#141226" d="M0 480h210v-160h190v240h160V250h230v300h150V380h220v220h170V300h270v700H0z"/>${tile(46, 58, '<path fill="#ffd27a" d="M8 10h16v26H8z"/>', 'M20 520h170v480H20zM230 360h150v640H230zM590 290h180v710H590zM960 420h180v580H960zM1350 340h230v660h-230z')}`)],
  shapes: [say('Shapes'), svg('<path fill="#f4f1ea" d="M0 0h1600v1000H0z"/><circle cx="380" cy="360" r="330" fill="#ff5a4f"/><path fill="#2f5fe0" d="M620 0h560L900 640z"/><path fill="#ffc53d" d="m1600 380-620 620h620z"/><circle cx="820" cy="820" r="230" fill="#17a37b"/><path fill="#171717" d="M1150 180h300v300h-300z"/><circle cx="1300" cy="330" r="90" fill="#f4f1ea"/>')],
  lines: [say('Stripes'), svg(`<path fill="#fff" d="M0 0h1600v1000H0z"/>${tile(56, 56, '<path fill="#111" d="M0 0h28l28 28v28zM0 28l28 28H0z"/>', 'M0 0h1600v1000H0z')}`)],
  own: [say('Your wallpaper'), 'url(/picture/wallpaper), linear-gradient(120deg, #3c4048, #23252a)'],
};
