// Content used to simulate the desktop in the preview canvas.

export const DISTRO_LOGOS: Record<string, string[]> = {
  arch: [
    '                   -`',
    '                  .o+`',
    '                 `ooo/',
    '                `+oooo:',
    '               `+oooooo:',
    '               -+oooooo+:',
    '             `/:-:++oooo+:',
    '            `/++++/+++++++:',
    '           `/++++++++++++++:',
    '          `/+++ooooooooooooo/`',
    '         ./ooosssso++osssssso+`',
    '        .oossssso-````/ossssss+`',
    '       -osssssso.      :ssssssso.',
    '      :osssssss/        osssso+++.',
    '     /ossssssss/        +ssssooo/-',
    '   `/ossssso+/:-        -:/+osssso+-',
    '  `+sso+:-`                 `.-/+oso:',
    ' `++:.                           `-/+/',
  ],
  debian: [
    '       _,met$$$$$gg.',
    '    ,g$$$$$$$$$$$$$$$P.',
    '  ,g$$P"     """Y$$.".',
    ' ,$$P\'              `$$$.',
    "',$$P       ,ggs.     `$$b:",
    '`d$$\'     ,$P"\'   .    $$$',
    ' $$P      d$\'     ,    $$P',
    ' $$:      $$.   -    ,d$$\'',
    ' $$;      Y$b._   _,d$P\'',
    ' Y$$.    `.`"Y$$$$P"\'',
    ' `$$b      "-.__',
    '  `Y$$',
    '   `Y$$.',
    '     `$$b.',
    '       `Y$$b.',
    '          `"Y$b._',
    '              `"""',
  ],
  ubuntu: [
    '                             ....',
    '              .\',:clooo:  .:looooo:.',
    "           .;looooooooc  .oooooooooo'",
    "        .;looooool:,''.  :ooooooooooc",
    "       ;looool;.         'oooooooooo,",
    "      ;clool'             .cooooooc.  ,,",
    "         ...                ......  .:oo,",
    "  .;clol:,.                        .loooo'",
    " :ooooooooo,                        'ooool",
    "'ooooooooooo.                        loooo.",
    "'ooooooooool                         coooo.",
    " ,loooooooc.                        .loooo.",
    "   .,;;;'.                          ;ooooc",
    "       ...                         ,ooool.",
    "    .cooooc.              ..',,'.  .cooo.",
    "      ;ooooo:.           ;oooooooc.  :l.",
    "       .coooooc,..      coooooooooo.",
  ],
  fedora: [
    '             .\',;::::;,\'.',
    "         .';:cccccccccccc:;,.",
    "      .;cccccccccccccccccccccc;.",
    "    .:cccccccccccccccccccccccccc:.",
    "  .;ccccccccccccc;.:dddl:.;ccccccc;.",
    " .:ccccccccccccc;OWMKOOXMWd;ccccccc:.",
    ".:ccccccccccccc;KMMc;cc;xMMc;ccccccc:.",
    ",cccccccccccccc;MMM.;cc;;WW:;cccccccc,",
    ":cccccccccccccc;MMM.;cccccccccccccccc:",
    ":ccccccc;oxOOOo;MMM000k.;cccccccccccc:",
    "cccccc;0MMKxdd:;MMMkddc.;cccccccccccc;",
    "ccccc;XMO';cccc;MMM.;cccccccccccccccc'",
    "ccccc;MMo;ccccc;MMW.;ccccccccccccccc;",
    "ccccc;0MNc.ccc.xMMd;ccccccccccccccc;",
    "cccccc;dNMWXXXWM0:;cccccccccccccc:,",
    "cccccccc;.:odl:.;cccccccccccccc:,.",
    ":cccccccccccccccccccccccccccc:'.",
  ],
};

export const DISTRO_SMALL: Record<string, string[]> = {
  arch: ['      /\\', '     /  \\', '    /\\   \\', '   /      \\', '  /   ,,   \\', ' /   |  |  -\\', '/_-\'\'    \'\'-_\\'],
  debian: ['  _____', ' /  __ \\', '|  /    |', '|  \\___-', '-_', '  --_'],
  ubuntu: ['         _', '     ---(_)', ' _/  ---  \\', '(_) |   |', '  \\  --- _/', '     ---(_)'],
  fedora: ['      _____', '     /   __)\\', '     |  /  \\ \\', '  ___|  |__/ /', ' / (_    _)_/', '/ /  |  |', '\\ \\__/  |', ' \\(_____/'],
};

export const DISTRO_NAMES: Record<string, string> = {
  arch: 'Arch Linux', debian: 'Debian GNU/Linux', ubuntu: 'Ubuntu', fedora: 'Fedora Linux',
};

/** 5-row block font for the big terminal clock (tty-clock style). */
const DIGITS: Record<string, string[]> = {
  '0': ['███', '█ █', '█ █', '█ █', '███'],
  '1': ['  █', '  █', '  █', '  █', '  █'],
  '2': ['███', '  █', '███', '█  ', '███'],
  '3': ['███', '  █', '███', '  █', '███'],
  '4': ['█ █', '█ █', '███', '  █', '  █'],
  '5': ['███', '█  ', '███', '  █', '███'],
  '6': ['███', '█  ', '███', '█ █', '███'],
  '7': ['███', '  █', '  █', '  █', '  █'],
  '8': ['███', '█ █', '███', '█ █', '███'],
  '9': ['███', '█ █', '███', '  █', '███'],
  ':': [' ', '█', ' ', '█', ' '],
};
export function bigText(s: string): string[] {
  const rows = ['', '', '', '', ''];
  for (const ch of s) {
    const g = DIGITS[ch] ?? DIGITS['0'];
    for (let i = 0; i < 5; i++) rows[i] += g[i].replace(/█/g, '██').replace(/ /g, '  ') + '  ';
  }
  return rows;
}

export const BONSAI = [
  '            &&& &&  & &&',
  '        && &\\/&\\|& ()|/ @, &&',
  '        &\\/(/&/&||/& /_/)_&/_&',
  '     &() &\\/&|()|/&\\/ \'%" & ()',
  '    &_\\_&&_\\ |& |&&/&__%_/_& &&',
  '  &&   && & &| &| /& & % ()& /&&',
  '   ()&_---()&\\&\\|&&-&&--%---()~',
  '       &&     \\|||',
  '               |||',
  '               |||',
  '               |||',
  '         , -=-~  .-^- _',
  '                ` ',
];

export const CODE_LINES: [string, string][] = [
  ['kw', 'fn main() {'],
  ['', '    let factory = Factory::new("my-linux");'],
  ['cm', '    // pick a distro, a theme, your tools'],
  ['', '    factory.distro(Distro::Arch)'],
  ['', '        .theme("catppuccin")'],
  ['', '        .packs(&["dev-base", "cyber-recon"])'],
  ['', '        .build()?;'],
  ['kw', '    println!("ready to boot");'],
  ['kw', '}'],
];

/** Typical app names, for dock icons and window titles. */
export function appLabel(id: string, apps: Record<string, { name: string }> | undefined): string {
  const aliases: Record<string, string> = { files: 'Files', browser: 'Browser', terminal: 'Terminal' };
  return aliases[id] ?? apps?.[id]?.name ?? id;
}

/** Stable color for an app icon. */
export function hashHue(s: string): number {
  let h = 0;
  for (const c of s) h = (h * 31 + c.charCodeAt(0)) % 360;
  return h;
}

export const SONGS = [
  { title: 'Midnight City', artist: 'M83' },
  { title: 'Nightcall', artist: 'Kavinsky' },
  { title: 'Resonance', artist: 'Home' },
];
