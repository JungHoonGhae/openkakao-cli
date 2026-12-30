import { createMDX } from 'fumadocs-mdx/next';

const withMDX = createMDX();

// Pages about the removed server login and database access.
const movedDocs = {
  'protocol/:path*': 'security/trust-model',
  'getting-started/authentication': 'getting-started/quickstart',
  'getting-started/transport-boundary': 'security/trust-model',
  'cli/auth': 'getting-started/quickstart',
  'cli/profile': 'cli/overview',
  'cli/friends': 'cli/overview',
  'cli/local-db': 'cli/overview',
  'cli/chat': 'cli/overview',
  'cli/message': 'cli/overview',
  'cli/media': 'automation/sending-messages',
  'cli/send': 'cli/local-send',
  'automation/media': 'automation/sending-messages',
};

/** @type {import('next').NextConfig} */
const config = {
  reactStrictMode: true,
  images: {
    unoptimized: true,
  },
  async redirects() {
    return Object.entries(movedDocs).map(([from, to]) => ({
      source: `/docs/${from}`,
      destination: `/docs/${to}`,
      permanent: true,
    }));
  },
};

export default withMDX(config);
