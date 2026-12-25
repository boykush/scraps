import { test, expect, type Page } from '@playwright/test';

/*
 * Lightweight browser smoke tests for a scraps-generated site, run against the
 * local `scraps serve`.
 *
 * The site serves its own scripts and fonts, but a scrap can still embed an
 * image or a card from another host. Such requests intermittently *stall* on CI
 * runners and a stall hangs the whole job, so every external request is
 * answered locally: the suite never depends on runner network weather.
 */
async function mockExternalRequests(page: Page) {
  await page.route('**/*', async (route) => {
    const url = route.request().url();
    if (url.includes('127.0.0.1') || url.includes('localhost')) {
      return route.continue();
    }
    return route.fulfill({ status: 200, contentType: 'text/plain', body: '' });
  });
}

test.beforeEach(async ({ page }) => {
  await mockExternalRequests(page);
});

test('get home', async ({ page }) => {
  await page.goto('/', { waitUntil: 'domcontentloaded' });

  // Expect a title "to contain" a substring.
  await expect(page).toHaveTitle(/Scraps Doc/);

  // The home is a designed listing — the README renders at /about/ instead.
  await expect(page.locator('div.index ul.scrap-rows')).toBeVisible();
  await expect(page.locator('.readme-block')).toHaveCount(0);
});

test('readme renders at its own about page', async ({ page }) => {
  await page.goto('/', { waitUntil: 'domcontentloaded' });
  await page.locator('.sidebar .brand-block a.about').click();

  await expect(page).toHaveURL(/\/about\/$/);
  const about_content = await page.locator('div.about .content').textContent();
  expect(about_content).toContain('What is Scraps?');
});

test('sort is a query facet on the list', async ({ page }) => {
  const active = page.locator('.facets .facet-sort .option[aria-current="true"]');

  await page.goto('/', { waitUntil: 'domcontentloaded' });
  await expect(active).toHaveText('updated');

  await page.goto('/?sort=backlinks', { waitUntil: 'domcontentloaded' });
  await expect(active).toHaveText('backlinks');

  await page.goto('/?sort=title', { waitUntil: 'domcontentloaded' });
  await expect(active).toHaveText('title');
  await expect(page.locator('.jump-bar .jump').first()).toBeVisible();
  await expect(page.locator('ul.scrap-rows li.group-head').first()).toBeVisible();
});

test('search scraps', async ({ page }) => {
  await page.goto('/', { waitUntil: 'domcontentloaded' });

  // The search handler is wired up by a module script after the index is
  // fetched; wait for it before driving the input.
  await page.waitForFunction(() => typeof (window as any).search === 'function');

  // Fill the [id="search-input"] input.
  await page.locator('[id="search-input"]').fill('What is');

  // Press Enter.
  await page.keyboard.press('Enter');

  // Expect the search results to contain "What is Scraps?" (auto-retries).
  await expect(page.locator('[id="search-results"]')).toContainText('What is Scraps?');
});

// Searches an index of the test's own, so ranking does not hang on the docs' wording.
async function searchIn(page: Page, index: object[], query: string): Promise<string[]> {
  await page.route('**/search_index.json', (route) =>
    route.fulfill({ json: index.map((scrap) => ({ url: '/', ...scrap })) }),
  );
  await page.goto('/', { waitUntil: 'domcontentloaded' });
  await page.waitForFunction(() => typeof (window as any).search === 'function');
  await page.locator('#search-input').pressSequentially(query);
  return page.locator('#search-results li').allTextContents();
}

test('search matches the fields of the CLI search, in the order of their weights', async ({ page }) => {
  const index = [
    { title: 'by description', description: 'Notes on sourdough' },
    { title: 'by headings', headings: ['Sourdough starter', 'Feeding sourdough', 'Baking sourdough'] },
    { title: 'by alias', aliases: ['levain', 'Sourdough bread'] },
    { title: 'Sourdough basics' },
    { title: 'unrelated', description: 'Notes on rye', headings: ['Shaping'], tags: ['Baking'] },
  ];
  expect(await searchIn(page, index, 'sourdough')).toEqual([
    'Sourdough basics',
    'by alias',
    'by headings',
    'by description',
  ]);
});

test('search matches a tag and a key that differs from the title', async ({ page }) => {
  const index = [
    { title: 'tables/Customer Orders', key: 'tables/purchases' },
    { title: 'Receipts', tags: ['Purchases'] },
    { title: 'Suppliers' },
  ];
  expect((await searchIn(page, index, 'purchases')).sort()).toEqual(['Receipts', 'tables/Customer Orders']);
});

for (const [query, expected] of [
  ['発酵', ['パンの発酵']], // two letters
  ['db', ['Choosing a DB for a bakery']], // at the end of a word, in any case
  ['bakery choosing', ['Choosing a DB for a bakery']], // words in any order
  ['choosing a db', ['Choosing a DB for a bakery']], // with a one-letter word
  ['choosing oven', []], // every word has to match
  ['sourdugh', ['Sourdough']], // a dropped letter
  ['sour cream', []], // no loose match
] as const) {
  test(`search for "${query}" in an index of titles alone`, async ({ page }) => {
    const index = ['パンの発酵', 'Choosing a DB for a bakery', 'Sourdough', 'Oven temperature'];
    const results = await searchIn(page, index.map((title) => ({ title })), query);
    expect(results).toEqual(expected);
  });
}

test('scripts, styles and fonts all come from the site', async ({ page }) => {
  // Other kinds are the wiki's own content: the docs' favicon is a remote image.
  const kinds = ['script', 'stylesheet', 'font'];
  const external: string[] = [];
  page.on('request', (request) => {
    const { hostname } = new URL(request.url());
    if (hostname !== '127.0.0.1' && kinds.includes(request.resourceType())) {
      external.push(request.url());
    }
  });

  // A page with a diagram, so every script a page can load is loaded.
  await page.goto('/scraps/Reference/Static%20Site/Pipeline.html', { waitUntil: 'load' });
  await expect(page.locator('code.mermaid svg')).toBeVisible();
  await page.evaluate(() => document.fonts.ready);

  expect(external).toEqual([]);
  expect(await page.evaluate(() => document.fonts.check('16px Rubik'))).toBe(true);
});

test('diagrams and code are rendered by the libraries the site serves', async ({ page }) => {
  await page.goto('/scraps/Reference/Static%20Site/Pipeline.html', { waitUntil: 'domcontentloaded' });

  await expect(page.locator('code.mermaid svg')).toBeVisible();

  await page.goto('/scraps/Reference/Markdown/Mermaid.html', { waitUntil: 'domcontentloaded' });
  await expect(page.locator('pre code.hljs').first()).toBeVisible();
});

test('pages are served at their names as written', async ({ page }) => {
  await page.goto('/?sort=title', { waitUntil: 'domcontentloaded' });

  // A title with a space and a `?`: the link is percent-encoded, and the dev
  // server has to decode it back to the file on disk.
  await page.locator('ul.scrap-rows a.row', { hasText: 'What is Scraps?' }).click();
  await expect(page).toHaveURL(/\/scraps\/Explanation\/What%20is%20Scraps%3F\.html$/);
  await expect(page.locator('h1.title')).toHaveText('What is Scraps?');

  // A type narrows the list through the query, and a tag's list lives under its name.
  await page.locator('p.type a.name').click();
  await expect(page).toHaveURL(/\/\?type=Explanation$/);
  await expect(page.locator('.facets .facet-type .option[aria-current="true"]')).toContainText('Explanation');

  await page.goto('/all-tags/', { waitUntil: 'domcontentloaded' });
  await page.locator('.tag-links a.link').first().click();
  await expect(page).toHaveURL(/\/tags\/.+\/$/);
  await expect(page.locator('div.index ul.scrap-rows')).toBeVisible();
});
