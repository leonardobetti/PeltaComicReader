import type { CapacitorConfig } from '@capacitor/cli';

const config: CapacitorConfig = {
  appId: 'com.pelta.comicreader',
  appName: 'Pelta Comic Reader',
  webDir: 'dist',
  server: {
    androidScheme: 'https'
  }
};

export default config;
