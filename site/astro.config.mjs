// @ts-check
import casoonPages from '@casoon/pages-theme';
import { defineConfig } from 'astro/config';

// Project page: https://casoon.github.io/runemark/ — `base` is the GitHub Pages path.
export default defineConfig({
  site: 'https://casoon.github.io/runemark',
  base: '/runemark/',
  integrations: [
    casoonPages({
      name: 'runemark',
      casoon: { path: '/tool-engineering/', label: 'Tool Engineering' },
      description:
        'Consistent, human-readable terminal presentation for Rust and Node.js command-line tools.',
      tagline: 'Terminal output for Rust and Node CLIs',
      repo: 'casoon/runemark',
      license: 'MIT',
      packages: [
        { label: 'crates.io', href: 'https://crates.io/crates/runemark' },
        { label: 'npm', href: 'https://www.npmjs.com/package/@casoon/runemark' },
        { label: 'docs.rs', href: 'https://docs.rs/runemark' },
      ],
      docsGroups: {
        'getting-started': 'Getting started',
        guides: 'Guides',
        reference: 'Reference',
      },
    }),
  ],
});
