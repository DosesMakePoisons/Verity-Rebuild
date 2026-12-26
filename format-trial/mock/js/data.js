// The model behind the shell. Example data only; nothing here is the real program.
//
// A FORMAT is a whole recipe for a kind of publication. It has four sections:
//   medium : what the publication is made of (its parts, page roles and rules)
//   page   : sheet size, margins, columns
//   type   : styles and line breaking
//   output : what it can be exported as
// A MEDIUM is the first section of a format. Several formats can share one medium.
// A format file (.verityformat) is data only. Nothing in it runs.

window.DATA = {
  mediums: {
    book: {
      id: 'book', name: 'Book',
      madeOf: 'Front matter, chapters, back matter',
      parts: [
        { kind: 'Front matter', holds: ['Half title', 'Title page', 'Contents'] },
        { kind: 'Chapter', holds: ['Chapter opener', 'Body pages'], repeats: true },
        { kind: 'Back matter', holds: ['Notes', 'Index'] }
      ],
      rules: [
        { id: 'recto', text: 'A chapter starts on a right-hand page', on: true },
        { id: 'oneStory', text: 'One story runs through each chapter', on: true },
        { id: 'runningHeads', text: 'Running heads name the chapter', on: true },
        { id: 'footnotes', text: 'Footnotes sit at the foot of the page', on: true },
        { id: 'jumps', text: 'A story may jump to a later page', on: false },
        { id: 'manyStories', text: 'Several stories may share a page', on: false }
      ],
      asks: [
        { id: 'title', label: 'Title', example: 'Tide Tables' },
        { id: 'author', label: 'Author', example: 'M. Okafor' },
        { id: 'chapters', label: 'Chapters to start with', example: '12', numeric: true }
      ]
    },
    magazine: {
      id: 'magazine', name: 'Magazine',
      madeOf: 'Cover, contents, departments, features',
      parts: [
        { kind: 'Cover', holds: ['Front cover'] },
        { kind: 'Contents', holds: ['Contents spread'] },
        { kind: 'Department', holds: ['Department pages'], repeats: true },
        { kind: 'Feature', holds: ['Feature opener', 'Feature pages'], repeats: true }
      ],
      rules: [
        { id: 'recto', text: 'A feature starts on a right-hand page', on: false },
        { id: 'oneStory', text: 'One story runs through each part', on: false },
        { id: 'runningHeads', text: 'Running heads name the chapter', on: false },
        { id: 'footnotes', text: 'Footnotes sit at the foot of the page', on: false },
        { id: 'jumps', text: 'A story may jump to a later page', on: true },
        { id: 'manyStories', text: 'Several stories may share a page', on: true }
      ],
      asks: [
        { id: 'title', label: 'Magazine name', example: 'Estuary' },
        { id: 'issue', label: 'Issue', example: 'No. 14, Spring' },
        { id: 'features', label: 'Features to start with', example: '4', numeric: true }
      ]
    },
    handout: {
      id: 'handout', name: 'Handout',
      madeOf: 'One run of pages with figures and equations',
      parts: [
        { kind: 'Pages', holds: ['First page', 'Following pages'] }
      ],
      rules: [
        { id: 'recto', text: 'A section starts on a right-hand page', on: false },
        { id: 'oneStory', text: 'One story runs through the whole handout', on: true },
        { id: 'runningHeads', text: 'Running heads name the section', on: false },
        { id: 'footnotes', text: 'Footnotes sit at the foot of the page', on: true },
        { id: 'jumps', text: 'A story may jump to a later page', on: false },
        { id: 'manyStories', text: 'Several stories may share a page', on: false }
      ],
      asks: [
        { id: 'title', label: 'Title', example: 'Dynamic pressure' },
        { id: 'course', label: 'Course or series', example: 'Fluids lab 3' }
      ]
    },
    poster: {
      id: 'poster', name: 'Poster',
      madeOf: 'One sheet',
      parts: [{ kind: 'Sheet', holds: ['The sheet'] }],
      rules: [
        { id: 'manyStories', text: 'Several stories may share a page', on: true }
      ],
      asks: [{ id: 'title', label: 'Title', example: 'Salt marsh survey 2026' }]
    },
    // Not installed at the start. It arrives inside the Academic journal format.
    journal: {
      id: 'journal', name: 'Journal', arrivesWith: 'journal-a4',
      madeOf: 'Front matter, articles, back matter',
      parts: [
        { kind: 'Front matter', holds: ['Masthead', 'Contents'] },
        { kind: 'Article', holds: ['Article opener', 'Article pages', 'References'], repeats: true },
        { kind: 'Back matter', holds: ['Instructions for authors'] }
      ],
      rules: [
        { id: 'recto', text: 'An article starts on a right-hand page', on: true },
        { id: 'oneStory', text: 'One story runs through each article', on: true },
        { id: 'runningHeads', text: 'Running heads name the article and authors', on: true },
        { id: 'footnotes', text: 'Footnotes sit at the foot of the column', on: true }
      ],
      asks: [
        { id: 'title', label: 'Journal name', example: 'Coastal Processes' },
        { id: 'volume', label: 'Volume and number', example: 'Vol. 9, No. 2' }
      ]
    }
  },

  // Sizes are in millimetres. `label` is how the size is shown to a person.
  formats: [
    {
      id: 'trade-6x9', name: 'Trade paperback', medium: 'book', installed: true, by: 'Verity', version: '1.2',
      page: { w: 152.4, h: 228.6, label: '6 × 9 in', margins: { top: 19, bottom: 22, inside: 22, outside: 16 }, cols: 1, facing: true },
      type: { styles: 14, body: 'Body 10.5 / 14', preset: 'Body', scheme: 'Exact', search: 'Whole paragraph' },
      output: ['Print PDF (PDF/X-4), 3 mm bleed', 'Reading PDF (PDF/UA-2)']
    },
    {
      id: 'pocket-novel', name: 'Pocket novel', medium: 'book', installed: true, by: 'Verity', version: '1.0',
      page: { w: 110, h: 178, label: '110 × 178 mm', margins: { top: 14, bottom: 16, inside: 17, outside: 11 }, cols: 1, facing: true },
      type: { styles: 9, body: 'Body 9.5 / 12.5', preset: 'Body', scheme: 'Exact', search: 'Whole paragraph' },
      output: ['Print PDF (PDF/X-4), 3 mm bleed']
    },
    {
      id: 'feature-mag', name: 'Feature magazine', medium: 'magazine', installed: true, by: 'Verity', version: '1.1',
      page: { w: 212.7, h: 276.2, label: '8⅜ × 10⅞ in', margins: { top: 15, bottom: 18, inside: 16, outside: 13 }, cols: 3, facing: true },
      type: { styles: 22, body: 'Body 9 / 11.5', preset: 'Body', scheme: 'Exact', search: 'Whole paragraph' },
      output: ['Print PDF (PDF/X-4), 3 mm bleed', 'Reading PDF (PDF/UA-2)']
    },
    {
      id: 'lab-handout', name: 'Lab handout', medium: 'handout', installed: true, by: 'Verity', version: '1.0',
      page: { w: 215.9, h: 279.4, label: 'Letter', margins: { top: 20, bottom: 20, inside: 22, outside: 22 }, cols: 1, facing: false },
      type: { styles: 11, body: 'Body 11 / 15', preset: 'Body', scheme: 'Exact', search: 'First fit' },
      output: ['Reading PDF (PDF/UA-2)', 'Print PDF (PDF/X-4)']
    },
    {
      id: 'journal-a4', name: 'Academic journal', medium: 'journal', installed: false, by: 'Harbour Press', version: '2.0',
      size: '48 KB', bringsMedium: 'journal',
      about: 'Two-column A4 journal with numbered references and article openers.',
      page: { w: 210, h: 297, label: 'A4', margins: { top: 22, bottom: 24, inside: 20, outside: 17 }, cols: 2, facing: true },
      type: { styles: 19, body: 'Body 9.5 / 12', preset: 'Body', scheme: 'Exact', search: 'Whole paragraph' },
      output: ['Print PDF (PDF/X-4)', 'Reading PDF (PDF/UA-2)']
    },
    {
      id: 'digest-mag', name: 'Digest magazine', medium: 'magazine', installed: false, by: 'Verity', version: '1.0',
      size: '31 KB',
      about: 'A small two-column magazine that fits a coat pocket.',
      page: { w: 139.7, h: 209.6, label: '5½ × 8¼ in', margins: { top: 12, bottom: 14, inside: 13, outside: 10 }, cols: 2, facing: true },
      type: { styles: 16, body: 'Body 8.5 / 11', preset: 'Body', scheme: 'Exact', search: 'Whole paragraph' },
      output: ['Print PDF (PDF/X-4), 3 mm bleed']
    },
    {
      id: 'zine-half', name: 'Zine', medium: 'magazine', installed: false, by: 'Corner Copy Club', version: '0.4',
      size: '12 KB',
      about: 'A folded half-letter zine. Loose rules, big type.',
      page: { w: 139.7, h: 215.9, label: 'Half letter', margins: { top: 10, bottom: 10, inside: 12, outside: 9 }, cols: 1, facing: true },
      type: { styles: 6, body: 'Body 10 / 13', preset: 'Body', scheme: 'Exact', search: 'First fit' },
      output: ['Print PDF (PDF/X-4)']
    },
    {
      id: 'poster-a0', name: 'Conference poster', medium: 'poster', installed: false, by: 'Verity', version: '1.0',
      size: '9 KB',
      about: 'A0 portrait, four columns, title band.',
      page: { w: 841, h: 1189, label: 'A0', margins: { top: 40, bottom: 40, inside: 40, outside: 40 }, cols: 4, facing: false },
      type: { styles: 8, body: 'Body 28 / 36', preset: 'Body', scheme: 'Exact', search: 'Whole paragraph' },
      output: ['Print PDF (PDF/X-4)']
    }
  ],

  // Publications already on the shelf.
  publications: [
    { id: 'tide', title: 'Tide Tables', format: 'trade-6x9', pages: 212, edited: 'Today', chapters: 12, footnotes: 3 },
    { id: 'estuary', title: 'Estuary No. 13', format: 'feature-mag', pages: 64, edited: 'Tuesday' },
    { id: 'pressure', title: 'Dynamic pressure', format: 'lab-handout', pages: 4, edited: '20 December' }
  ],

  format(id) { return this.formats.find(f => f.id === id); },
  medium(id) { return this.mediums[id]; }
};
