# Search Console for Nexa

The Pages build uses the HTTPS base URL returned by GitHub Pages. It emits
English and Indonesian pages, reciprocal hreflang links, canonical URLs,
social metadata, JSON-LD and a five-page sitemap. It only writes robots.txt
for a root domain because the project subdirectory cannot set host-wide rules.

## Verify ownership

1. Open [Google Search Console](https://search.google.com/search-console/).
   Add a URL-prefix property matching the live Pages URL, including the
   repository path and trailing slash. The default is
   https://nexa4-id.github.io/nexa-runtime/.
2. Select HTML tag verification. Copy only the public content value.
   In GitHub open Settings, Secrets and variables, Actions, Variables.
   Create a repository variable named GOOGLE_SITE_VERIFICATION with that value.
3. Run Publish Nexa website and registry from main. Confirm the tag in the
   deployed page source, then choose Verify in Search Console. Keep the
   variable configured to retain verification.
4. Submit sitemap.xml under this property. Inspect both the home URL and
   id.html. Check that each language has its own canonical URL.
5. If you switch domains, follow [domain setup](domain.md), verify the new
   property and submit its sitemap. Search engines determine indexing times.

## Local checks

Run from the checkout with Python 3.9+ and Node 22.

```sh
python tools/test_site.py
node tools/test_play.cjs
python tools/build_site.py target/seo-preview
python -m http.server 8080 --bind 127.0.0.1 --directory target/seo-preview
```

Visit http://127.0.0.1:8080/ and http://127.0.0.1:8080/id.html.
Use a fresh output path on each build. To preview a custom domain, supply
--site-url with an HTTPS base. Without public release metadata, downloads
remain marked as pending.

See [Google ownership verification](https://support.google.com/webmasters/answer/9008080)
and [sitemap submission](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap).
