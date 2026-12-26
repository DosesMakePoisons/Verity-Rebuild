// What the Home screen shows. Example data only.
// One entry per tab after "Open projects". Each is a medium: its formats, the open
// projects that belong to it, and how that medium is worked (which is what will later
// decide the tools and toolbars the program shows for it).
// Page sizes are in millimetres, in the same shape Shell.pageThumb takes.

window.HOME = {
  // The three files already open. They appear on the first tab, and again on the tab
  // of their medium.
  projects: [
    { id: 'tide', title: 'Tide Tables', tab: 'books', format: 'Trade paperback', pages: 212, edited: 'Today',
      page: { w: 152.4, h: 228.6, margins: { top: 19, bottom: 22, inside: 22, outside: 16 }, cols: 1, facing: true } },
    { id: 'estuary', title: 'Estuary No. 13', tab: 'magazines', format: 'Feature magazine', pages: 64, edited: 'Tuesday',
      page: { w: 212.7, h: 276.2, margins: { top: 15, bottom: 18, inside: 16, outside: 13 }, cols: 3, facing: true } },
    { id: 'pressure', title: 'Dynamic pressure', tab: 'dynamic', format: 'Lab handout', pages: 4, edited: '20 December',
      page: { w: 215.9, h: 279.4, margins: { top: 20, bottom: 20, inside: 22, outside: 22 }, cols: 1, facing: false } }
  ],

  tabs: [
    {
      id: 'books', label: 'Books', one: 'book',
      formats: [
        { name: 'Trade paperback', size: '6 × 9 in', page: { w: 152.4, h: 228.6, margins: { top: 19, bottom: 22, inside: 22, outside: 16 }, cols: 1, facing: true } },
        { name: 'Pocket novel', size: '110 × 178 mm', page: { w: 110, h: 178, margins: { top: 14, bottom: 16, inside: 17, outside: 11 }, cols: 1, facing: true } },
        { name: 'Royal hardback', size: '156 × 234 mm', page: { w: 156, h: 234, margins: { top: 21, bottom: 25, inside: 23, outside: 18 }, cols: 1, facing: true } },
        { name: 'Large print', size: '7 × 10 in', page: { w: 177.8, h: 254, margins: { top: 22, bottom: 24, inside: 25, outside: 20 }, cols: 1, facing: true } }
      ],
      work: {
        move: 'Pour', moveSays: 'Write or bring in the text and pick a format. The program makes every page.',
        opensOn: 'Write',
        tools: ['Styles', 'Chapters', 'Notes', 'Contents', 'Index', 'Page settings'],
        text: ['Chapter title', 'Body', 'Block quote', 'Note', 'Running head'],
        frames: 'Made by the program from the page settings',
        choices: ['Trim size', 'Body type and size', 'How a chapter opens', 'Running heads', 'Notes at the foot or the end']
      },
      go: { flow: 'start', label: 'Walk through starting a book' }
    },
    {
      id: 'magazines', label: 'Magazines', one: 'magazine',
      formats: [
        { name: 'Feature magazine', size: '8⅜ × 10⅞ in', page: { w: 212.7, h: 276.2, margins: { top: 15, bottom: 18, inside: 16, outside: 13 }, cols: 3, facing: true } },
        { name: 'Digest magazine', size: '5½ × 8¼ in', page: { w: 139.7, h: 209.6, margins: { top: 12, bottom: 14, inside: 13, outside: 10 }, cols: 2, facing: true } },
        { name: 'Tabloid', size: '280 × 430 mm', page: { w: 280, h: 430, margins: { top: 16, bottom: 18, inside: 15, outside: 14 }, cols: 5, facing: true } },
        { name: 'Zine', size: 'Half letter', page: { w: 139.7, h: 215.9, margins: { top: 10, bottom: 10, inside: 12, outside: 9 }, cols: 1, facing: true } }
      ],
      later: 'To come: small formats for a single feature or department, because a magazine can change its look from page to page.',
      work: {
        move: 'Place', moveSays: 'Drag frames, pictures and furniture onto the spread. The text threads through what you place.',
        opensOn: 'Arrange',
        tools: ['Frames', 'Pictures', 'Furniture', 'Grid', 'Threads', 'Colour'],
        text: ['Headline', 'Standfirst', 'Body', 'Pull quote', 'Caption', 'Byline', 'Folio'],
        frames: 'Text frame, picture frame, furniture; placed by hand on the grid',
        choices: ['Column grid', 'Cover style', 'How a feature opens', 'The look of each department', 'Folios and running feet']
      },
      go: { flow: 'switch', label: 'Walk through turning a book into a magazine' }
    },
    {
      id: 'scripts', label: 'Scripts', one: 'script',
      formats: [
        { name: 'Feature screenplay', size: 'Letter', page: { w: 215.9, h: 279.4, margins: { top: 25, bottom: 25, inside: 38, outside: 25 }, cols: 1, facing: false } },
        { name: 'Shooting script', size: 'Letter', page: { w: 215.9, h: 279.4, margins: { top: 25, bottom: 25, inside: 44, outside: 32 }, cols: 1, facing: false } },
        { name: 'Television hour', size: 'Letter', page: { w: 215.9, h: 279.4, margins: { top: 25, bottom: 25, inside: 38, outside: 25 }, cols: 1, facing: false } },
        { name: 'Screenplay, A4', size: 'A4', page: { w: 210, h: 297, margins: { top: 25, bottom: 30, inside: 38, outside: 22 }, cols: 1, facing: false } }
      ],
      work: {
        move: 'Next', moveSays: 'Enter gives the kind of line that usually comes next. Tab changes it. The pages make themselves.',
        opensOn: 'Write',
        tools: ['Kind of line', 'Scenes', 'Cast', 'Revisions'],
        text: ['Scene heading', 'Action', 'Character', 'Parenthetical', 'Dialogue', 'Transition'],
        frames: 'None by hand',
        choices: ['Feature or shooting script', 'Scene numbers', 'Revision colours', 'Title page']
      },
      go: { flow: 'script', label: 'Try writing a screenplay' }
    },
    {
      id: 'playbooks', label: 'Playbooks', one: 'playbook',
      formats: [
        { name: 'Manuscript play', size: 'Letter', page: { w: 215.9, h: 279.4, margins: { top: 25, bottom: 25, inside: 38, outside: 25 }, cols: 1, facing: false } },
        { name: 'Acting edition', size: '133 × 203 mm', page: { w: 133, h: 203, margins: { top: 14, bottom: 16, inside: 17, outside: 12 }, cols: 1, facing: true } },
        { name: 'Prompt book', size: 'A4', page: { w: 210, h: 297, margins: { top: 20, bottom: 22, inside: 22, outside: 70 }, cols: 1, facing: false } }
      ],
      work: {
        move: 'Next', moveSays: 'The same writing view as a screenplay, with the kinds of line a play uses.',
        opensOn: 'Write',
        tools: ['Kind of line', 'Acts and scenes', 'Cast', 'Cues'],
        text: ['Act and scene heading', 'Stage direction', 'Character', 'Dialogue'],
        frames: 'None by hand',
        choices: ['Manuscript or acting edition', 'Names at the left or centred', 'Cue numbers', 'Room for the prompt copy']
      },
      go: { flow: 'script', label: 'Try the writing view' }
    },
    {
      id: 'comics', label: 'Comic books', one: 'comic book',
      formats: [
        { name: 'Standard comic', size: '168 × 260 mm', page: { w: 168, h: 260, margins: { top: 12, bottom: 12, inside: 12, outside: 12 }, cols: 2, facing: true } },
        { name: 'Pocket volume', size: '128 × 182 mm', page: { w: 128, h: 182, margins: { top: 10, bottom: 10, inside: 12, outside: 8 }, cols: 2, facing: true } },
        { name: 'Album', size: '215 × 290 mm', page: { w: 215, h: 290, margins: { top: 14, bottom: 14, inside: 14, outside: 14 }, cols: 3, facing: true } },
        { name: 'Newspaper strip', size: '330 × 100 mm', page: { w: 330, h: 100, margins: { top: 5, bottom: 5, inside: 5, outside: 5 }, cols: 4, facing: false } }
      ],
      work: {
        move: 'Draw a box', moveSays: 'Drag a rough box where a panel should go. The program tidies it to the grid and numbers the reading order.',
        opensOn: 'Arrange',
        tools: ['Panels', 'Gutters', 'Balloons', 'Captions', 'Sound', 'Page layouts'],
        text: ['Caption', 'Balloon', 'Sound'],
        frames: 'Panel, balloon, caption box; drawn by hand, tidied by the program',
        choices: ['Page size', 'Gutter width', 'Tiers to a page', 'Lettering', 'Framed pages or pictures to the edge', 'Reading direction']
      },
      go: { flow: 'comic', label: 'Try laying out a page' }
    },
    {
      id: 'papers', label: 'Papers and journals', one: 'paper',
      formats: [
        { name: 'Academic journal', size: 'A4, two columns', page: { w: 210, h: 297, margins: { top: 22, bottom: 24, inside: 20, outside: 17 }, cols: 2, facing: true } },
        { name: 'Conference paper', size: 'Letter, two columns', page: { w: 215.9, h: 279.4, margins: { top: 19, bottom: 25, inside: 17, outside: 17 }, cols: 2, facing: false } },
        { name: 'Preprint', size: 'A4, one column', page: { w: 210, h: 297, margins: { top: 30, bottom: 30, inside: 32, outside: 32 }, cols: 1, facing: false } }
      ],
      work: {
        move: 'Insert', moveSays: 'Write in the columns and insert a figure, table, chart or equation. The program numbers it, captions it and finds it a place.',
        opensOn: 'Write',
        tools: ['Sections', 'Figures', 'Tables', 'Charts', 'Equations', 'References'],
        text: ['Title', 'Abstract', 'Heading', 'Body', 'Caption', 'Reference'],
        frames: 'Columns by the program; figures and tables float by rule',
        choices: ['One column or two', 'Reference style', 'Where figures go', 'How things are numbered']
      },
      go: { flow: 'get', label: 'Walk through getting a journal format' }
    },
    {
      id: 'math', label: 'Math', one: 'math document',
      formats: [
        { name: 'Lecture notes', size: 'A4', page: { w: 210, h: 297, margins: { top: 25, bottom: 28, inside: 28, outside: 28 }, cols: 1, facing: false } },
        { name: 'Problem set', size: 'Letter', page: { w: 215.9, h: 279.4, margins: { top: 22, bottom: 22, inside: 25, outside: 25 }, cols: 1, facing: false } },
        { name: 'Monograph', size: '170 × 240 mm', page: { w: 170, h: 240, margins: { top: 22, bottom: 25, inside: 24, outside: 19 }, cols: 1, facing: true } }
      ],
      work: {
        move: 'Set an equation', moveSays: 'Type the mathematics where it belongs in the sentence or on a line of its own. The program sets it, numbers it and keeps every reference to it right.',
        opensOn: 'Write',
        tools: ['Equations', 'Theorems and proofs', 'Numbering', 'References', 'Symbols'],
        text: ['Definition', 'Theorem', 'Proof', 'Equation', 'Remark'],
        frames: 'Made by the program',
        choices: ['Numbering by section or straight through', 'Equation numbers left or right', 'How a theorem is set']
      },
      go: null
    },
    {
      id: 'dynamic', label: 'Dynamic documents', one: 'dynamic document',
      formats: [
        { name: 'Lab handout', size: 'Letter', page: { w: 215.9, h: 279.4, margins: { top: 20, bottom: 20, inside: 22, outside: 22 }, cols: 1, facing: false } },
        { name: 'Interactive report', size: 'A4', page: { w: 210, h: 297, margins: { top: 22, bottom: 24, inside: 24, outside: 24 }, cols: 1, facing: false } },
        { name: 'Data sheet', size: 'A4, two columns', page: { w: 210, h: 297, margins: { top: 15, bottom: 15, inside: 15, outside: 15 }, cols: 2, facing: false } }
      ],
      work: {
        move: 'Bind a value', moveSays: 'Name a value once and use it in the text, a table, a chart or a formula. Change it and everything that uses it follows.',
        opensOn: 'Write',
        tools: ['Values', 'Calculations', 'Tables', 'Charts', 'Controls', 'Scripts'],
        text: ['Body', 'Caption', 'Value', 'Formula'],
        frames: 'Chart, table, control; placed by rule',
        choices: ['What a reader may change', 'Units', 'Reading PDF or web page']
      },
      go: null
    }
  ]
};
