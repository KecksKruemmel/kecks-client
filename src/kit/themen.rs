use super::geraet::{Look, look};

#[rustfmt::skip]
pub const PLAIN: [Look; 12] = [
    Look { flat: true, ..look("dunkel", "Dunkel", 0x131416, 0x1c1d20, 0xececee, 0x9195a0, 0xffa76b, 0x0d0e10, true) },
    Look { flat: true, ..look("hell", "Hell", 0xfafafb, 0xffffff, 0x1b1c1f, 0x646872, 0xc2511a, 0xf0f0f3, false) },
    Look { flat: true, ..look("keks", "Keks", 0x1b1512, 0x281f19, 0xf4e9dc, 0xa8937f, 0xe8a95b, 0x14100d, true) },
    Look { flat: true, ..look("mocha", "Mocha", 0x1e1e2e, 0x2a2a3c, 0xcdd6f4, 0xa6adc8, 0xcba6f7, 0x181825, true) },
    Look { flat: true, ..look("latte", "Latte", 0xeff1f5, 0xfafbfd, 0x4c4f69, 0x6c6f85, 0x8839ef, 0xe6e9ef, false) },
    Look { flat: true, ..look("rose", "Rosé Pine", 0x191724, 0x24213a, 0xe0def4, 0x908caa, 0xebbcba, 0x13111c, true) },
    Look { flat: true, ..look("tokyo", "Tokyo Night", 0x1a1b26, 0x24283b, 0xc0caf5, 0x8790b8, 0x7aa2f7, 0x16161e, true) },
    Look { flat: true, ..look("nord", "Nord", 0x2e3440, 0x3b4252, 0xeceff4, 0xa9b3c5, 0x88c0d0, 0x292e39, true) },
    Look { flat: true, ..look("wald", "Everforest", 0x2d353b, 0x3a454a, 0xd3c6aa, 0xa9b5ab, 0xa7c080, 0x232a2e, true) },
    Look { flat: true, ..look("gruvbox", "Gruvbox", 0x282828, 0x35312e, 0xebdbb2, 0xa89984, 0xfe8019, 0x1d2021, true) },
    Look { flat: true, ..look("minze", "Minze", 0x111816, 0x1b2521, 0xe6f2ec, 0x8aa399, 0x7fd1b0, 0x0c1210, true) },
    Look { flat: true, ..look("himbeere", "Himbeere", 0x191114, 0x271b20, 0xf5e6ea, 0xa88c94, 0xee7a98, 0x130c0f, true) },
];
