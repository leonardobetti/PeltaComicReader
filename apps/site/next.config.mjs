/** @type {import('next').NextConfig} */
const nextConfig = {
  images: {
    unoptimized: true,
  },
  turbopack: {
    rules: {
      '*.wgsl': {
        loaders: [{ loader: '@vgpu/wgsl/loader-webpack', options: { minify: true } }],
        as: '*.js',
      },
    },
  },
}

export default nextConfig
