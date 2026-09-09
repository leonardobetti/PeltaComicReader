/// <reference types="vite/client" />

declare module "libarchive.js/main.js" {
  export class Archive {
    static init(options?: { workerUrl?: string }): { workerUrl: string }
    static open(file: File, options?: { workerUrl?: string } | null): Promise<Archive>
    hasEncryptedData(): Promise<boolean | null>
    getFilesArray(): Promise<
      Array<{ file: { name: string; extract(): Promise<File> }; path: string }>
    >
    extractFiles(
      extractCallback?: (info: { file: File; path: string }) => void,
    ): Promise<Record<string, unknown>>
  }
}

declare module "*.svg?raw" {
  const content: string
  export default content
}
