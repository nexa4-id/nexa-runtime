# Custom domain for Nexa

The project site currently targets https://nexa4-id.github.io/nexa-runtime/.
The repository does not reserve or register a domain.

1. Choose a hostname controlled by the project owner. Check existing website,
   mail and verification records before making DNS changes.
2. Verify ownership in the GitHub account or organization Pages settings
   using the TXT record GitHub supplies. Retain that record.
3. In the repository Pages settings add the verified custom hostname. The
   project uses GitHub Actions for deployment. Configure the hostname there.
4. For a subdomain, use a CNAME pointing to nexa4-id.github.io without any
   path. For an apex domain follow the current [GitHub Pages DNS instructions](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site).
   Avoid wildcard DNS records.
5. Wait for GitHub's DNS check and certificate, then enable Enforce HTTPS.
   Verify the home page, catalog, index.json, playground and release links
   in an unauthenticated browser. The registry client requires a direct
   HTTPS response and does not follow redirects. Update NEXA_REGISTRY in
   local projects and any external launch scripts to the new base URL.
6. If reverting, remove the custom DNS mapping before detaching the domain
   in GitHub. Keep the repository and release downloads available.
