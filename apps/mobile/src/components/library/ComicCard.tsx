import * as Haptics from "expo-haptics"
import { MoreHorizontal } from "lucide-react-native"
import { type GestureResponderEvent, Pressable, StyleSheet, Text, View } from "react-native"

import type { ComicRecord } from "@/bridge"
import { t } from "@/i18n"
import type { Language } from "@/prefs"
import type { ThemePalette } from "@/theme"

import { CoverThumb } from "./CoverThumb"
import {
  comicProgressPercent,
  comicProgressRatio,
  formatComicSubtitle,
  formatCompactMeta,
  formatPageBadge,
} from "./helpers"
import { PressableScale } from "./PressableScale"

type ComicCardProps = {
  comic: ComicRecord
  thumbPath?: string | null
  requestThumb?: (comicId: number) => void
  cardWidth: number
  coverHeight: number
  palette: ThemePalette
  language: Language
  onPress: (comic: ComicRecord) => void
  onOpenMenu: (comic: ComicRecord) => void
}

export function ComicCard({
  comic,
  thumbPath,
  requestThumb,
  cardWidth,
  coverHeight,
  palette,
  language,
  onPress,
  onOpenMenu,
}: ComicCardProps) {
  const ratio = comicProgressRatio(comic)
  const showProgress = comic.status === "reading" || comic.status === "finished"
  const badge = formatPageBadge(comic, {
    done: t(language, "libraryDone"),
    unread: t(language, "libraryUnread"),
    pagePrefix: t(language, "libraryPagePrefix"),
  })
  const subtitle = formatComicSubtitle(comic)

  const handleMenuPress = (event: GestureResponderEvent) => {
    event.stopPropagation()
    void Haptics.selectionAsync()
    onOpenMenu(comic)
  }

  return (
    <PressableScale
      onPress={() => onPress(comic)}
      accessibilityRole="button"
      accessibilityLabel={`${comic.title}, ${badge}`}
      style={{ width: cardWidth }}
      contentStyle={styles.gridCard}
    >
      <View
        style={[
          styles.coverFrame,
          {
            width: cardWidth,
            height: coverHeight,
            borderColor: palette.border,
            backgroundColor: palette.surface,
          },
        ]}
      >
        <CoverThumb
          comicId={comic.id}
          thumbPath={thumbPath}
          requestThumb={requestThumb}
          palette={palette}
          variant="comic"
          iconSize={28}
          style={StyleSheet.absoluteFill}
        />

        <View style={styles.pageBadge} pointerEvents="none">
          <Text style={styles.pageBadgeText} numberOfLines={1}>
            {badge}
          </Text>
        </View>

        <Pressable
          onPress={handleMenuPress}
          onPressIn={(event) => event.stopPropagation()}
          pressRetentionOffset={12}
          accessibilityRole="button"
          accessibilityLabel={`More options for ${comic.title}`}
          style={({ pressed }) => [styles.menuHitArea, pressed && styles.menuPressed]}
        >
          <View style={styles.menuPill}>
            <MoreHorizontal size={16} color="#ffffff" strokeWidth={2.2} />
          </View>
        </Pressable>

        {showProgress ? (
          <View style={styles.coverProgressTrack} pointerEvents="none">
            <View
              style={[
                styles.coverProgressFill,
                {
                  width: `${Math.round(ratio * 100)}%`,
                  backgroundColor: palette.progressFill,
                },
              ]}
            />
          </View>
        ) : null}
      </View>

      <View style={styles.gridMeta}>
        <Text
          style={[styles.gridTitle, { color: palette.text }]}
          numberOfLines={2}
          ellipsizeMode="tail"
        >
          {comic.title}
        </Text>
        {subtitle ? (
          <Text
            style={[styles.gridSubtitle, { color: palette.textMuted }]}
            numberOfLines={1}
            ellipsizeMode="tail"
          >
            {subtitle}
          </Text>
        ) : null}
      </View>
    </PressableScale>
  )
}

type CompactComicRowProps = {
  comic: ComicRecord
  thumbPath?: string | null
  requestThumb?: (comicId: number) => void
  palette: ThemePalette
  language: Language
  onPress: (comic: ComicRecord) => void
  onOpenMenu: (comic: ComicRecord) => void
}

export function CompactComicRow({
  comic,
  thumbPath,
  requestThumb,
  palette,
  language,
  onPress,
  onOpenMenu,
}: CompactComicRowProps) {
  const percent = comicProgressPercent(comic)
  const meta = formatCompactMeta(comic)
  const statusLabel =
    comic.status === "finished"
      ? t(language, "libraryDone")
      : comic.status === "unread"
        ? t(language, "libraryUnread")
        : `${percent}%`

  const handleMenuPress = (event: GestureResponderEvent) => {
    event.stopPropagation()
    void Haptics.selectionAsync()
    onOpenMenu(comic)
  }

  return (
    <PressableScale
      onPress={() => onPress(comic)}
      accessibilityRole="button"
      accessibilityLabel={`${comic.title}, ${statusLabel}`}
      contentStyle={[
        styles.listRow,
        {
          backgroundColor: palette.surface,
          borderColor: palette.border,
        },
      ]}
    >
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
          comicId={comic.id}
          thumbPath={thumbPath}
          requestThumb={requestThumb}
          palette={palette}
          variant="comic"
          iconSize={18}
          style={StyleSheet.absoluteFill}
        />
      </View>

      <View style={styles.listBody}>
        <Text
          style={[styles.listTitle, { color: palette.text }]}
          numberOfLines={1}
          ellipsizeMode="tail"
        >
          {comic.title}
        </Text>
        {meta ? (
          <Text
            style={[styles.listMeta, { color: palette.textMuted }]}
            numberOfLines={1}
            ellipsizeMode="tail"
          >
            {meta}
          </Text>
        ) : null}

        <View style={styles.listProgressRow}>
          <View style={[styles.listProgressTrack, { backgroundColor: palette.progressTrack }]}>
            <View
              style={[
                styles.listProgressFill,
                {
                  width: `${percent}%`,
                  backgroundColor: palette.progressFill,
                },
              ]}
            />
          </View>
          <Text style={[styles.listPercent, { color: palette.textMuted }]}>{statusLabel}</Text>
        </View>
      </View>

      <Pressable
        onPress={handleMenuPress}
        onPressIn={(event) => event.stopPropagation()}
        pressRetentionOffset={12}
        accessibilityRole="button"
        accessibilityLabel={`More options for ${comic.title}`}
        style={({ pressed }) => [styles.listMenuButton, pressed && styles.menuPressed]}
      >
        <MoreHorizontal size={20} color={palette.textMuted} strokeWidth={2} />
      </Pressable>
    </PressableScale>
  )
}

const styles = StyleSheet.create({
  gridCard: {
    gap: 8,
  },
  coverFrame: {
    borderRadius: 12,
    borderWidth: 1,
    overflow: "hidden",
    position: "relative",
  },
  pageBadge: {
    position: "absolute",
    top: 8,
    left: 8,
    maxWidth: "62%",
    paddingHorizontal: 7,
    paddingVertical: 3,
    borderRadius: 6,
    backgroundColor: "rgba(18, 20, 26, 0.78)",
  },
  pageBadgeText: {
    color: "#ffffff",
    fontSize: 11,
    fontWeight: "600",
    fontVariant: ["tabular-nums"],
  },
  menuHitArea: {
    position: "absolute",
    top: 0,
    right: 0,
    width: 44,
    height: 44,
    alignItems: "flex-end",
    justifyContent: "flex-start",
    paddingTop: 6,
    paddingRight: 6,
  },
  menuPill: {
    width: 30,
    height: 30,
    borderRadius: 15,
    backgroundColor: "rgba(18, 20, 26, 0.72)",
    alignItems: "center",
    justifyContent: "center",
  },
  menuPressed: {
    opacity: 0.72,
  },
  coverProgressTrack: {
    position: "absolute",
    left: 0,
    right: 0,
    bottom: 0,
    height: 4,
    backgroundColor: "rgba(18, 20, 26, 0.42)",
  },
  coverProgressFill: {
    height: "100%",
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
  },
  listRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 12,
    paddingLeft: 10,
    paddingRight: 4,
    paddingVertical: 10,
    borderRadius: 12,
    borderWidth: 1,
  },
  listThumbFrame: {
    width: 48,
    height: 68,
    borderRadius: 8,
    borderWidth: 1,
    overflow: "hidden",
  },
  listBody: {
    flex: 1,
    minWidth: 0,
    gap: 5,
  },
  listTitle: {
    fontSize: 15,
    lineHeight: 20,
    fontWeight: "600",
  },
  listMeta: {
    fontSize: 12,
    lineHeight: 16,
    fontWeight: "400",
  },
  listProgressRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
    marginTop: 2,
  },
  listProgressTrack: {
    flex: 1,
    height: 4,
    borderRadius: 999,
    overflow: "hidden",
  },
  listProgressFill: {
    height: "100%",
    borderRadius: 999,
  },
  listPercent: {
    fontSize: 12,
    lineHeight: 16,
    fontWeight: "500",
    fontVariant: ["tabular-nums"],
    minWidth: 38,
    textAlign: "right",
  },
  listMenuButton: {
    width: 44,
    height: 44,
    alignItems: "center",
    justifyContent: "center",
    borderRadius: 10,
  },
})
