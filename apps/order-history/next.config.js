//@ts-check

const BACKEND_URL = process.env.BACKEND_URL ?? 'http://localhost:8080';

/** @type {import('next').NextConfig} */
const nextConfig = {
  async rewrites() {
    return [
      { source: '/api/:path*', destination: `${BACKEND_URL}/api/:path*` },
      {
        source: '/swagger-ui/:path*',
        destination: `${BACKEND_URL}/swagger-ui/:path*`,
      },
      {
        source: '/api-docs/:path*',
        destination: `${BACKEND_URL}/api-docs/:path*`,
      },
    ];
  },
};

module.exports = nextConfig;
