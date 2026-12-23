import { Image } from "expo-image"
import { BookOpen, Folder } from "lucide-react-native"
import { useEffect, useState } from "react"
import { type StyleProp, StyleSheet, View, type ViewStyle } from "react-native"
import { useReducedMotion } from "react-native-reanimated"

import type { ThemePalette } from "@/theme"

import { toFileUri } from "./helpers"

type CoverThumbProps = {
  comicId: number | null
  thumbPath?: string | null
  requestThumb?: (comicId: number) => void
  palette: ThemePalette
  variant?: "comic" | "folder"
  iconSize?: number
  style?: StyleProp<ViewStyle>
}

export function CoverThumb({
  comicId,
  thumbPath,
  requestThumb,
  palette,
  variant = "comic",
  iconSize = 26,
  style,
}: CoverThumbProps) {
  const reducedMotion = useReducedMotion()
  const [failedUri, setFailedUri] = useState<string | null>(null)

  useEffect(() => {
    if (comicId !== null && !thumbPath && requestThumb) {
      requestThumb(comicId)
    }
  }, [comicId, thumbPath, requestThumb])

  const candidateUri = thumbPath ? toFileUri(thumbPath) : null
  const imageUri = candidateUri && failedUri !== candidateUri ? candidateUri : null

  return (
    <View style={[styles.container, { backgroundColor: palette.surfaceHover }, style]}>
      {imageUri ? (
        <Image
          source={{ uri: imageUri }}
          style={StyleSheet.absoluteFill}
          contentFit="cover"
          transition={reducedMotion ? 0 : 120}
          recyclingKey={comicId !== null ? `cover-${comicId}` : undefined}
          onError={() => setFailedUri(imageUri)}
        />
      ) : (
        <View style={styles.placeholder} pointerEvents="none">
          <View style={[styles.spine, { backgroundColor: palette.border }]} />
          {variant === "folder" ? (
            <Folder size={iconSize} color={palette.textMuted} strokeWidth={1.6} />
          ) : (
            <BookOpen size={iconSize} color={palette.textMuted} strokeWidth={1.6} />
          )}
        </View>
      )}
    </View>
  )
}

const styles = StyleSheet.create({
  container: {
    overflow: "hidden",
    position: "relative",
  },
  placeholder: {
    ...StyleSheet.absoluteFill,
    alignItems: "center",
    justifyContent: "center",
  },
  spine: {
    position: "absolute",
    left: 0,
    top: 0,
    bottom: 0,
    width: 4,
    opacity: 0.55,
  },
})
