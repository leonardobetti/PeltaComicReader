// Native bridge: Open with… / Share intents → cached File (streamed, no base64).
import { Capacitor, registerPlugin, type PluginListenerHandle } from "@capacitor/core"
import { fileFromUrlChunked } from "./read-file-chunked"

export type OpenedComic = {
  name?: string
  path?: string
  size?: number
  mimeType?: string
}

type OpenComicPlugin = {
  consumePending(): Promise<OpenedComic>
  addListener(
    eventName: "comicOpened",
    listenerFunc: (comic: OpenedComic) => void,
  ): Promise<PluginListenerHandle>
}

const OpenComic = registerPlugin<OpenComicPlugin>("OpenComic")

/** Turn a native cache path into a browser File via convertFileSrc + chunked fetch. */
export async function fileFromOpenedComic(comic: OpenedComic): Promise<File | null> {
  if (!comic.path || !comic.name) return null
  const url = Capacitor.convertFileSrc(comic.path)
  return fileFromUrlChunked(url, comic.name, { mimeType: comic.mimeType })
}

export async function consumePendingOpenComic(): Promise<File | null> {
  if (!Capacitor.isNativePlatform()) return null
  const pending = await OpenComic.consumePending()
  if (!pending?.path) return null
  return fileFromOpenedComic(pending)
}

export function listenOpenComic(onComic: (file: File) => void): () => void {
  if (!Capacitor.isNativePlatform()) return () => {}

  let handle: PluginListenerHandle | undefined
  void OpenComic.addListener("comicOpened", (comic) => {
    void fileFromOpenedComic(comic)
      .then((file) => {
        if (file) onComic(file)
      })
      .catch((err) => console.error("OpenComic listener error:", err))
  }).then((h) => {
    handle = h
  })

  return () => {
    void handle?.remove()
  }
}
