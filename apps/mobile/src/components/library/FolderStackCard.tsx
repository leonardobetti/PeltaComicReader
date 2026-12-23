import { ChevronRight, Layers } from "lucide-react-native"
import { StyleSheet, Text, View } from "react-native"

import type { FolderSummary } from "@/bridge"
import { t } from "@/i18n"
import type { Language } from "@/prefs"
import type { ThemePalette } from "@/theme"

import { CoverThumb } from "./CoverThumb"
import { PressableScale } from "./PressableScale"

const STACK_OFFSET = 10

type FolderStackCardProps = {
  folder: FolderSummary
  thumbPath?: string | null
  requestThumb?: (comicId: number) => void
  cardWidth: number
  coverHeight: number
  palette: ThemePalette
  language: Language
  onPress: (folder: FolderSummary) => void
}

export function FolderStackCard({
  folder,
  thumbPath,
  requestThumb,
  cardWidth,
  coverHeight,
  palette,
  language,
  onPress,
}: FolderStackCardProps) {
  const countLabel = `${folder.itemCount} ${t(language, "libraryItems")}`
  const frontHeight = coverHeight - STACK_OFFSET

  return (
    <PressableScale
      onPress={() => onPress(folder)}
      accessibilityRole="button"
      accessibilityLabel={`${folder.name}, ${countLabel}`}
      style={{ width: cardWidth }}
      contentStyle={styles.gridCard}
    >
      <View style={[styles.stackStage, { width: cardWidth, height: coverHeight }]}>
        <View
          pointerEvents="none"
          style={[
            styles.peekBack,
            {
              backgroundColor: palette.sidebarBg,
              borderColor: palette.border,
              height: frontHeight,
            },
          ]}
        />
        <View
          pointerEvents="none"
          style={[
            styles.peekMiddle,
            {
              backgroundColor: palette.surfaceElevated,
              borderColor: palette.border,
              height: frontHeight,
            },
          ]}
        />
        <View
          style={[
            styles.frontCover,
            {
              height: frontHeight,
              borderColor: palette.border,
              backgroundColor: palette.surface,
            },
          ]}
        >
          <CoverThumb
            comicId={folder.coverComicId}
            thumbPath={thumbPath}
            requestThumb={requestThumb}
            palette={palette}
            variant="folder"
            iconSize={28}
            style={StyleSheet.absoluteFill}
          />
          <View style={styles.countBadge} pointerEvents="none">
            <Layers size={11} color="#ffffff" strokeWidth={2.2} />
            <Text style={styles.countBadgeText} numberOfLines={1}>
              {countLabel}
            </Text>
          </View>
        </View>
      </View>

      <View style={styles.gridMeta}>
        <Text
          style={[styles.gridTitle, { color: palette.text }]}
          numberOfLines={2}
          ellipsizeMode="tail"
        >
          {folder.name}
        </Text>
        <Text
          style={[styles.gridSubtitle, { color: palette.textMuted }]}
          numberOfLines={1}
          ellipsizeMode="tail"
        >
          {countLabel}
        </Text>
      </View>
    </PressableScale>
  )
}

type CompactFolderRowProps = {
  folder: FolderSummary
  thumbPath?: string | null
  requestThumb?: (comicId: number) => void
  palette: ThemePalette
  language: Language
  onPress: (folder: FolderSummary) => void
}

export function CompactFolderRow({
  folder,
  thumbPath,
  requestThumb,
  palette,
  language,
  onPress,
}: CompactFolderRowProps) {
  const countLabel = `${folder.itemCount} ${t(language, "libraryItems")}`

  return (
    <PressableScale
      onPress={() => onPress(folder)}
      accessibilityRole="button"
      accessibilityLabel={`${folder.name}, ${countLabel}`}
      contentStyle={[
        styles.listRow,
        {
          backgroundColor: palette.surface,
          borderColor: palette.border,
        },
      ]}
    >
      <View style={styles.listThumbStack}>
        <View
          pointerEvents="none"
          style={[
            styles.listPeek,
            {
              backgroundColor: palette.sidebarBg,
              borderColor: palette.border,
            },
          ]}
        />
        <View
          style={[
            styles.listThumbFrame,
            {
              borderColor: palette.border,
              backgroundColor: palette.surfaceHover,
            },
          ]}
        >
          <CoverThumb
            comicId={folder.coverComicId}
            thumbPath={thumbPath}
            requestThumb={requestThumb}
            palette={palette}
            variant="folder"
            iconSize={18}
            style={StyleSheet.absoluteFill}
          />
        </View>
      </View>

      <View style={styles.listBody}>
        <Text
          style={[styles.listTitle, { color: palette.text }]}
          numberOfLines={1}
          ellipsizeMode="tail"
        >
          {folder.name}
        </Text>
        <Text style={[styles.listCount, { color: palette.textMuted }]} numberOfLines={1}>
          {countLabel}
        </Text>
      </View>

      <View style={styles.listChevron} pointerEvents="none">
        <ChevronRight size={18} color={palette.textMuted} strokeWidth={2} />
      </View>
    </PressableScale>
  )
}

const styles = StyleSheet.create({
  gridCard: {
    gap: 8,
  },
  stackStage: {
    position: "relative",
  },
  peekBack: {
    position: "absolute",
    top: 0,
    left: 10,
    right: 10,
    borderRadius: 11,
    borderWidth: 1,
  },
  peekMiddle: {
    position: "absolute",
    top: 5,
    left: 5,
    right: 5,
    borderRadius: 11,
    borderWidth: 1,
  },
  frontCover: {
    position: "absolute",
    top: STACK_OFFSET,
    left: 0,
    right: 0,
    borderRadius: 12,
    borderWidth: 1,
    overflow: "hidden",
  },
  countBadge: {
    position: "absolute",
    left: 8,
    bottom: 8,
    flexDirection: "row",
    alignItems: "center",
    gap: 4,
    paddingHorizontal: 8,
    paddingVertical: 4,
    borderRadius: 999,
    backgroundColor: "rgba(18, 20, 26, 0.78)",
  },
  countBadgeText: {
    color: "#ffffff",
    fontSize: 11,
    fontWeight: "600",
    fontVariant: ["tabular-nums"],
  },
  gridMeta: {
    gap: 2,
    minHeight: 52,
  },
  gridTitle: {
    fontSize: 14,
    lineHeight: 18,
    fontWeight: "600",
  },
  gridSubtitle: {
    fontSize: 12,
    lineHeight: 16,
    fontWeight: "400",
    fontVariant: ["tabular-nums"],
  },
  listRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 12,
    paddingLeft: 10,
    paddingRight: 12,
    paddingVertical: 10,
    borderRadius: 12,
    borderWidth: 1,
  },
  listThumbStack: {
    width: 48,
    height: 68,
    position: "relative",
  },
  listPeek: {
    position: "absolute",
    top: 0,
    left: 4,
    right: 4,
    bottom: 5,
    borderRadius: 7,
    borderWidth: 1,
  },
  listThumbFrame: {
    position: "absolute",
    top: 4,
    left: 0,
    right: 0,
    bottom: 0,
    borderRadius: 8,
    borderWidth: 1,
    overflow: "hidden",
  },
  listBody: {
    flex: 1,
    minWidth: 0,
    gap: 4,
  },
  listTitle: {
    fontSize: 15,
    lineHeight: 20,
    fontWeight: "600",
  },
  listCount: {
    fontSize: 13,
    lineHeight: 17,
    fontWeight: "400",
    fontVariant: ["tabular-nums"],
  },
  listChevron: {
    width: 32,
    height: 32,
    alignItems: "center",
    justifyContent: "center",
  },
})
