import * as Haptics from "expo-haptics"
import {
  AlertTriangle,
  ArrowLeft,
  Check,
  CheckCircle2,
  Circle,
  FolderInput,
  FolderPlus,
  Pencil,
  Trash2,
} from "lucide-react-native"
import { useCallback, useEffect, useState } from "react"
import {
  ActivityIndicator,
  KeyboardAvoidingView,
  Modal,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  View,
} from "react-native"
import {
  GestureDetector,
  GestureHandlerRootView,
  usePanGesture,
} from "react-native-gesture-handler"
import Animated, {
  cancelAnimation,
  Easing,
  Extrapolation,
  interpolate,
  ReduceMotion,
  useAnimatedStyle,
  useReducedMotion,
  useSharedValue,
  withSpring,
  withTiming,
} from "react-native-reanimated"
import { useSafeAreaInsets } from "react-native-safe-area-context"
import { scheduleOnRN } from "react-native-worklets"

import type { ComicRecord, FolderSummary } from "@/bridge"
import { t } from "@/i18n"
import type { Language } from "@/prefs"
import type { ThemePalette } from "@/theme"

import { CoverThumb } from "./CoverThumb"
import {
  getAvailableMoveFolders,
  isValidNewFolderName,
  resolveSheetPrimaryAction,
  sanitizeFolderName,
} from "./helpers"
import { PressableScale } from "./PressableScale"

const DEFAULT_SHEET_HEIGHT = 420
const EASE_OUT = Easing.bezier(0.23, 1, 0.32, 1)

type SheetMode = "actions" | "move" | "rename" | "confirmRemove"

function project(velocity: number, decelerationRate = 0.998): number {
  "worklet"
  return ((velocity / 1000) * decelerationRate) / (1 - decelerationRate)
}

function rubberband(overshoot: number, dimension: number, constant = 0.55): number {
  "worklet"
  return (overshoot * dimension * constant) / (dimension + constant * Math.abs(overshoot))
}

type ComicActionSheetProps = {
  comic: ComicRecord | null
  thumbPath?: string | null
  folders: FolderSummary[]
  palette: ThemePalette
  language: Language
  onClose: () => void
  onToggleReadStatus: (comic: ComicRecord, markRead: boolean) => Promise<void>
  onMoveComic: (comic: ComicRecord, destinationRelFolder: string) => Promise<void>
  onRenameComic: (comic: ComicRecord, newTitle: string) => Promise<void>
  onCreateFolder: (parentRelFolder: string, name: string) => Promise<string | null>
  onRemoveComic: (comic: ComicRecord) => Promise<void>
}

export function ComicActionSheet({
  comic,
  thumbPath,
  folders,
  palette,
  language,
  onClose,
  onToggleReadStatus,
  onMoveComic,
  onRenameComic,
  onCreateFolder,
  onRemoveComic,
}: ComicActionSheetProps) {
  const insets = useSafeAreaInsets()
  const reducedMotion = useReducedMotion()
  const [renderedComic, setRenderedComic] = useState<ComicRecord | null>(comic)
  const [mode, setMode] = useState<SheetMode>("actions")
  const [busy, setBusy] = useState(false)
  const [newFolderName, setNewFolderName] = useState("")
  const [renameDraft, setRenameDraft] = useState("")
  const [creatingFolder, setCreatingFolder] = useState(false)
  const [inlineError, setInlineError] = useState<string | null>(null)

  const sheetHeight = useSharedValue(DEFAULT_SHEET_HEIGHT)
  const translateY = useSharedValue(DEFAULT_SHEET_HEIGHT)
  const dragContext = useSharedValue(0)

  useEffect(() => {
    if (comic) {
      setRenderedComic(comic)
      setMode("actions")
      setBusy(false)
      setNewFolderName("")
      setRenameDraft(comic.title)
      setCreatingFolder(false)
      setInlineError(null)
      if (reducedMotion) {
        translateY.set(0)
      } else {
        translateY.set(sheetHeight.get())
        translateY.set(
          withSpring(0, {
            duration: 300,
            dampingRatio: 0.85,
            reduceMotion: ReduceMotion.System,
          }),
        )
      }
    }
  }, [comic, reducedMotion, sheetHeight, translateY])

  const finishClose = useCallback(() => {
    setRenderedComic(null)
    onClose()
  }, [onClose])

  const animateDismiss = useCallback(() => {
    if (busy) {
      return
    }
    if (reducedMotion) {
      finishClose()
      return
    }
    translateY.set(
      withTiming(
        sheetHeight.get(),
        {
          duration: 200,
          easing: EASE_OUT,
          reduceMotion: ReduceMotion.System,
        },
        (finished) => {
          if (finished) {
            scheduleOnRN(finishClose)
          }
        },
      ),
    )
  }, [busy, finishClose, reducedMotion, sheetHeight, translateY])

  const isTopDialog = mode === "rename"

  const pan = usePanGesture({
    activeOffsetY: [-10, 10],
    enabled: !busy && !isTopDialog,
    onActivate: () => {
      cancelAnimation(translateY)
      dragContext.set(translateY.get())
    },
    onUpdate: (event) => {
      const next = dragContext.get() + event.translationY
      translateY.set(next >= 0 ? next : rubberband(next, sheetHeight.get()))
    },
    onDeactivate: (event) => {
      const h = sheetHeight.get()
      const projected = translateY.get() + project(event.velocityY)
      if (projected > h * 0.35) {
        translateY.set(
          withSpring(
            h,
            {
              duration: 280,
              dampingRatio: 1,
              velocity: event.velocityY,
              overshootClamping: true,
              reduceMotion: ReduceMotion.System,
            },
            (finished) => {
              if (finished) {
                scheduleOnRN(finishClose)
              }
            },
          ),
        )
      } else {
        translateY.set(
          withSpring(0, {
            duration: 300,
            dampingRatio: 0.8,
            velocity: event.velocityY,
            reduceMotion: ReduceMotion.System,
          }),
        )
        scheduleOnRN(Haptics.impactAsync, Haptics.ImpactFeedbackStyle.Light)
      }
    },
  })

  const sheetAnimatedStyle = useAnimatedStyle(() => ({
    transform: [{ translateY: translateY.get() }],
  }))

  const backdropAnimatedStyle = useAnimatedStyle(() => ({
    opacity: interpolate(
      translateY.get(),
      [0, Math.max(sheetHeight.get(), 1)],
      [1, 0],
      Extrapolation.CLAMP,
    ),
  }))

  if (!renderedComic) {
    return null
  }

  const activeComic = renderedComic
  const primaryReadAction = resolveSheetPrimaryAction(activeComic)
  const pagesWord = t(language, "libraryPages")
  const badge =
    activeComic.pageCount && activeComic.pageCount > 0
      ? activeComic.status === "reading"
        ? `${Math.min(activeComic.currentPage + 1, activeComic.pageCount)} / ${activeComic.pageCount} ${pagesWord}`
        : activeComic.status === "finished"
          ? `${activeComic.pageCount} ${pagesWord} · ${t(language, "libraryDone")}`
          : `${activeComic.pageCount} ${pagesWord}`
      : activeComic.status === "finished"
        ? t(language, "libraryDone")
        : t(language, "libraryUnread")
  const moveOptions = getAvailableMoveFolders(
    folders,
    activeComic.relPath,
    t(language, "libraryTitle"),
  )

  const handleToggleRead = async () => {
    setBusy(true)
    setInlineError(null)
    try {
      await onToggleReadStatus(activeComic, primaryReadAction === "markRead")
      void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success)
      setBusy(false)
      finishClose()
    } catch (error) {
      setBusy(false)
      setInlineError(error instanceof Error ? error.message : String(error))
    }
  }

  const handleMoveTo = async (destinationRelFolder: string) => {
    setBusy(true)
    setInlineError(null)
    try {
      await onMoveComic(activeComic, destinationRelFolder)
      void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success)
      setBusy(false)
      finishClose()
    } catch (error) {
      setBusy(false)
      setInlineError(error instanceof Error ? error.message : String(error))
    }
  }

  const handleCreateAndMove = async () => {
    const cleanName = sanitizeFolderName(newFolderName)
    if (!isValidNewFolderName(cleanName)) {
      return
    }
    setCreatingFolder(true)
    setInlineError(null)
    try {
      const createdRelPath = await onCreateFolder("", cleanName)
      setNewFolderName("")
      if (createdRelPath !== null) {
        await onMoveComic(activeComic, createdRelPath)
        void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success)
        setCreatingFolder(false)
        finishClose()
        return
      }
      setCreatingFolder(false)
    } catch (error) {
      setCreatingFolder(false)
      setInlineError(error instanceof Error ? error.message : String(error))
    }
  }

  const handleConfirmRename = async () => {
    const clean = sanitizeFolderName(renameDraft)
    if (!isValidNewFolderName(clean)) {
      return
    }
    setBusy(true)
    setInlineError(null)
    try {
      await onRenameComic(activeComic, clean)
      void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success)
      setBusy(false)
      finishClose()
    } catch (error) {
      setBusy(false)
      setInlineError(error instanceof Error ? error.message : String(error))
    }
  }

  const handleConfirmRemove = async () => {
    setBusy(true)
    setInlineError(null)
    try {
      void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Medium)
      await onRemoveComic(activeComic)
      setBusy(false)
      finishClose()
    } catch (error) {
      setBusy(false)
      setInlineError(error instanceof Error ? error.message : String(error))
    }
  }

  return (
    <Modal
      visible={Boolean(renderedComic)}
      transparent
      animationType="none"
      statusBarTranslucent
      onRequestClose={animateDismiss}
    >
      <GestureHandlerRootView style={styles.modalRoot}>
        <Animated.View style={[styles.backdrop, backdropAnimatedStyle]}>
          <Pressable
            style={StyleSheet.absoluteFill}
            onPress={animateDismiss}
            accessibilityRole="button"
            accessibilityLabel={t(language, "libraryCancel")}
          />
        </Animated.View>

        <KeyboardAvoidingView
          behavior="padding"
          enabled={!isTopDialog}
          pointerEvents="box-none"
          style={[
            styles.contentContainer,
            isTopDialog ? styles.topDialogContainer : styles.bottomSheetContainer,
          ]}
        >
          <GestureDetector gesture={pan}>
            <Animated.View
              onLayout={(event) => {
                const measured = event.nativeEvent.layout.height
                if (measured > 0) {
                  sheetHeight.set(measured)
                }
              }}
              style={[
                isTopDialog ? styles.topDialog : styles.sheet,
                {
                  backgroundColor: palette.surfaceElevated,
                  borderColor: palette.border,
                  paddingBottom: isTopDialog ? 16 : Math.max(insets.bottom, 16) + 8,
                },
                isTopDialog && {
                  marginTop: Math.max(insets.top, 16) + 12,
                  marginHorizontal: 14,
                },
                !isTopDialog && sheetAnimatedStyle,
              ]}
            >
              {!isTopDialog ? (
                <View style={styles.grabberRow} pointerEvents="none">
                  <View style={[styles.grabber, { backgroundColor: palette.border }]} />
                </View>
              ) : null}

              {mode === "actions" ? (
                <View style={styles.section}>
                  <View style={styles.comicHeader}>
                    <View
                      style={[
                        styles.miniCover,
                        {
                          borderColor: palette.border,
                          backgroundColor: palette.surfaceHover,
                        },
                      ]}
                    >
                      <CoverThumb
                        comicId={activeComic.id}
                        thumbPath={thumbPath}
                        palette={palette}
                        iconSize={16}
                        style={StyleSheet.absoluteFill}
                      />
                    </View>
                    <View style={styles.comicHeaderMeta}>
                      <Text style={[styles.comicTitle, { color: palette.text }]} numberOfLines={2}>
                        {activeComic.title}
                      </Text>
                      <Text style={[styles.comicBadge, { color: palette.textMuted }]}>{badge}</Text>
                    </View>
                  </View>

                  <View style={[styles.divider, { backgroundColor: palette.border }]} />

                  <PressableScale
                    disabled={busy}
                    onPress={() => void handleToggleRead()}
                    accessibilityRole="button"
                    accessibilityLabel={
                      primaryReadAction === "markRead"
                        ? t(language, "libraryMarkRead")
                        : t(language, "libraryMarkUnread")
                    }
                    contentStyle={[styles.actionRow, { backgroundColor: palette.surface }]}
                  >
                    {primaryReadAction === "markRead" ? (
                      <CheckCircle2 size={20} color={palette.accentText} strokeWidth={2} />
                    ) : (
                      <Circle size={20} color={palette.textMuted} strokeWidth={2} />
                    )}
                    <Text style={[styles.actionText, { color: palette.text }]}>
                      {primaryReadAction === "markRead"
                        ? t(language, "libraryMarkRead")
                        : t(language, "libraryMarkUnread")}
                    </Text>
                  </PressableScale>

                  <PressableScale
                    disabled={busy}
                    onPress={() => {
                      void Haptics.selectionAsync()
                      setInlineError(null)
                      setMode("move")
                    }}
                    accessibilityRole="button"
                    accessibilityLabel={t(language, "libraryMoveTitle")}
                    contentStyle={[styles.actionRow, { backgroundColor: palette.surface }]}
                  >
                    <FolderInput size={20} color={palette.text} strokeWidth={2} />
                    <Text style={[styles.actionText, { color: palette.text }]}>
                      {t(language, "libraryMoveTitle")}
                    </Text>
                  </PressableScale>

                  <PressableScale
                    disabled={busy}
                    onPress={() => {
                      void Haptics.selectionAsync()
                      setRenameDraft(activeComic.title)
                      setInlineError(null)
                      setMode("rename")
                    }}
                    accessibilityRole="button"
                    accessibilityLabel={t(language, "libraryRename")}
                    contentStyle={[styles.actionRow, { backgroundColor: palette.surface }]}
                  >
                    <Pencil size={19} color={palette.text} strokeWidth={2} />
                    <Text style={[styles.actionText, { color: palette.text }]}>
                      {t(language, "libraryRename")}
                    </Text>
                  </PressableScale>

                  <View style={[styles.divider, { backgroundColor: palette.border }]} />

                  <PressableScale
                    disabled={busy}
                    onPress={() => {
                      void Haptics.selectionAsync()
                      setInlineError(null)
                      setMode("confirmRemove")
                    }}
                    accessibilityRole="button"
                    accessibilityLabel={t(language, "libraryRemove")}
                    contentStyle={[styles.actionRow, { backgroundColor: palette.surface }]}
                  >
                    <Trash2 size={20} color={palette.danger} strokeWidth={2} />
                    <Text style={[styles.actionText, { color: palette.danger }]}>
                      {t(language, "libraryRemove")}
                    </Text>
                  </PressableScale>
                </View>
              ) : null}

              {mode === "move" ? (
                <View style={styles.section}>
                  <View style={styles.subHeader}>
                    <PressableScale
                      onPress={() => {
                        setInlineError(null)
                        setMode("actions")
                      }}
                      accessibilityRole="button"
                      accessibilityLabel={t(language, "libraryCancel")}
                      contentStyle={styles.backButton}
                    >
                      <ArrowLeft size={20} color={palette.text} strokeWidth={2} />
                    </PressableScale>
                    <Text style={[styles.subHeaderTitle, { color: palette.text }]}>
                      {t(language, "libraryMoveTitle")}
                    </Text>
                  </View>

                  <ScrollView
                    style={styles.folderList}
                    contentContainerStyle={styles.folderListContent}
                    keyboardShouldPersistTaps="handled"
                  >
                    {moveOptions.map((option) => (
                      <PressableScale
                        key={option.relPath || "__root__"}
                        disabled={busy || option.isCurrent}
                        onPress={() => void handleMoveTo(option.relPath)}
                        accessibilityRole="button"
                        accessibilityLabel={option.label}
                        contentStyle={[
                          styles.folderRow,
                          {
                            backgroundColor: option.isCurrent
                              ? palette.surfaceHover
                              : palette.surface,
                            borderColor: palette.border,
                            paddingLeft: 14 + option.depth * 14,
                          },
                        ]}
                      >
                        <Text
                          style={[
                            styles.folderRowLabel,
                            {
                              color: option.isCurrent ? palette.textMuted : palette.text,
                            },
                          ]}
                          numberOfLines={1}
                        >
                          {option.label}
                        </Text>
                        {option.isCurrent ? (
                          <Check size={17} color={palette.accentText} strokeWidth={2.3} />
                        ) : null}
                      </PressableScale>
                    ))}
                  </ScrollView>

                  <View style={[styles.divider, { backgroundColor: palette.border }]} />

                  <Text style={[styles.newFolderHeading, { color: palette.textMuted }]}>
                    {t(language, "libraryNewFolderTitle")}
                  </Text>
                  <View style={styles.newFolderRow}>
                    <View
                      style={[
                        styles.newFolderInputBox,
                        {
                          backgroundColor: palette.surface,
                          borderColor: palette.border,
                        },
                      ]}
                    >
                      <FolderPlus size={17} color={palette.textMuted} strokeWidth={2} />
                      <TextInput
                        value={newFolderName}
                        onChangeText={setNewFolderName}
                        placeholder={t(language, "libraryNewFolderPlaceholder")}
                        placeholderTextColor={palette.textMuted}
                        returnKeyType="done"
                        onSubmitEditing={() => void handleCreateAndMove()}
                        style={[styles.newFolderInput, { color: palette.text }]}
                      />
                    </View>
                    <PressableScale
                      disabled={creatingFolder || !isValidNewFolderName(newFolderName)}
                      onPress={() => void handleCreateAndMove()}
                      accessibilityRole="button"
                      accessibilityLabel={t(language, "libraryCreate")}
                      contentStyle={[styles.createButton, { backgroundColor: palette.accent }]}
                    >
                      {creatingFolder ? (
                        <ActivityIndicator size="small" color={palette.accentFg} />
                      ) : (
                        <Text style={[styles.createButtonText, { color: palette.accentFg }]}>
                          {t(language, "libraryCreate")}
                        </Text>
                      )}
                    </PressableScale>
                  </View>
                </View>
              ) : null}

              {mode === "confirmRemove" ? (
                <View style={styles.section}>
                  <View style={styles.confirmHeader}>
                    <View
                      style={[styles.dangerIconWell, { backgroundColor: palette.surfaceHover }]}
                    >
                      <AlertTriangle size={22} color={palette.danger} strokeWidth={2} />
                    </View>
                    <View style={styles.confirmCopy}>
                      <Text style={[styles.subHeaderTitle, { color: palette.text }]}>
                        {t(language, "libraryRemoveTitle")}
                      </Text>
                      <Text style={[styles.confirmBody, { color: palette.textMuted }]}>
                        {t(language, "libraryRemoveBody")}
                      </Text>
                      <Text
                        style={[styles.confirmFileName, { color: palette.text }]}
                        numberOfLines={1}
                      >
                        {activeComic.title}
                      </Text>
                    </View>
                  </View>

                  <View style={styles.confirmActions}>
                    <PressableScale
                      disabled={busy}
                      onPress={() => setMode("actions")}
                      accessibilityRole="button"
                      accessibilityLabel={t(language, "libraryCancel")}
                      style={styles.confirmButtonSlot}
                      contentStyle={[
                        styles.confirmButton,
                        {
                          backgroundColor: palette.surface,
                          borderColor: palette.border,
                          borderWidth: 1,
                        },
                      ]}
                    >
                      <Text style={[styles.confirmButtonText, { color: palette.text }]}>
                        {t(language, "libraryCancel")}
                      </Text>
                    </PressableScale>

                    <PressableScale
                      disabled={busy}
                      onPress={() => void handleConfirmRemove()}
                      accessibilityRole="button"
                      accessibilityLabel={t(language, "libraryRemoveConfirm")}
                      style={styles.confirmButtonSlot}
                      contentStyle={[styles.confirmButton, { backgroundColor: palette.danger }]}
                    >
                      {busy ? (
                        <ActivityIndicator size="small" color="#ffffff" />
                      ) : (
                        <Text style={[styles.confirmButtonText, { color: "#ffffff" }]}>
                          {t(language, "libraryRemoveConfirm")}
                        </Text>
                      )}
                    </PressableScale>
                  </View>
                </View>
              ) : null}

              {mode === "rename" ? (
                <View style={styles.section}>
                  <View style={styles.subHeader}>
                    <PressableScale
                      onPress={() => {
                        setInlineError(null)
                        setMode("actions")
                      }}
                      accessibilityRole="button"
                      accessibilityLabel={t(language, "libraryCancel")}
                      contentStyle={styles.backButton}
                    >
                      <ArrowLeft size={20} color={palette.text} strokeWidth={2} />
                    </PressableScale>
                    <Text style={[styles.subHeaderTitle, { color: palette.text }]}>
                      {t(language, "libraryRename")}
                    </Text>
                  </View>

                  <View
                    style={[
                      styles.renameInputRow,
                      {
                        backgroundColor: palette.surface,
                        borderColor: palette.border,
                      },
                    ]}
                  >
                    <TextInput
                      value={renameDraft}
                      onChangeText={setRenameDraft}
                      placeholder={t(language, "libraryRenamePlaceholder")}
                      placeholderTextColor={palette.textMuted}
                      autoFocus
                      selectTextOnFocus
                      returnKeyType="done"
                      onSubmitEditing={() => void handleConfirmRename()}
                      style={[styles.renameInput, { color: palette.text }]}
                    />
                    {activeComic.format ? (
                      <Text style={[styles.extBadge, { color: palette.textMuted }]}>
                        {`.${activeComic.format}`}
                      </Text>
                    ) : null}
                  </View>

                  <View style={styles.confirmActions}>
                    <PressableScale
                      disabled={busy}
                      onPress={() => {
                        setInlineError(null)
                        setMode("actions")
                      }}
                      accessibilityRole="button"
                      accessibilityLabel={t(language, "libraryCancel")}
                      style={styles.confirmButtonSlot}
                      contentStyle={[
                        styles.confirmButton,
                        {
                          backgroundColor: palette.surface,
                          borderColor: palette.border,
                          borderWidth: 1,
                        },
                      ]}
                    >
                      <Text style={[styles.confirmButtonText, { color: palette.text }]}>
                        {t(language, "libraryCancel")}
                      </Text>
                    </PressableScale>

                    <PressableScale
                      disabled={busy || !isValidNewFolderName(sanitizeFolderName(renameDraft))}
                      onPress={() => void handleConfirmRename()}
                      accessibilityRole="button"
                      accessibilityLabel={t(language, "libraryRename")}
                      style={styles.confirmButtonSlot}
                      contentStyle={[styles.confirmButton, { backgroundColor: palette.accent }]}
                    >
                      {busy ? (
                        <ActivityIndicator size="small" color={palette.accentFg} />
                      ) : (
                        <Text style={[styles.confirmButtonText, { color: palette.accentFg }]}>
                          {t(language, "libraryRename")}
                        </Text>
                      )}
                    </PressableScale>
                  </View>
                </View>
              ) : null}

              {inlineError ? (
                <Text style={[styles.errorText, { color: palette.danger }]}>{inlineError}</Text>
              ) : null}
            </Animated.View>
          </GestureDetector>
        </KeyboardAvoidingView>
      </GestureHandlerRootView>
    </Modal>
  )
}

const styles = StyleSheet.create({
  modalRoot: {
    flex: 1,
  },
  contentContainer: {
    flex: 1,
  },
  bottomSheetContainer: {
    justifyContent: "flex-end",
  },
  topDialogContainer: {
    justifyContent: "flex-start",
  },
  backdrop: {
    ...StyleSheet.absoluteFill,
    backgroundColor: "rgba(10, 12, 18, 0.48)",
  },
  topDialog: {
    borderRadius: 14,
    borderWidth: 1,
    paddingHorizontal: 16,
    paddingTop: 14,
    elevation: 12,
    shadowColor: "#000000",
    shadowOpacity: 0.24,
    shadowRadius: 16,
    shadowOffset: { width: 0, height: 8 },
  },
  sheet: {
    borderTopLeftRadius: 22,
    borderTopRightRadius: 22,
    borderTopWidth: 1,
    borderLeftWidth: 1,
    borderRightWidth: 1,
    paddingHorizontal: 18,
    paddingTop: 10,
    maxHeight: "82%",
  },
  grabberRow: {
    alignItems: "center",
    paddingBottom: 12,
  },
  grabber: {
    width: 40,
    height: 4,
    borderRadius: 999,
  },
  section: {
    gap: 10,
  },
  comicHeader: {
    flexDirection: "row",
    alignItems: "center",
    gap: 12,
    paddingBottom: 4,
  },
  renameInputRow: {
    flexDirection: "row",
    alignItems: "center",
    minHeight: 44,
    borderRadius: 8,
    borderWidth: 1,
    paddingHorizontal: 12,
    gap: 6,
  },
  renameInput: {
    flex: 1,
    fontSize: 15,
    paddingVertical: 10,
  },
  extBadge: {
    fontSize: 13,
    fontWeight: "500",
  },
  miniCover: {
    width: 40,
    height: 58,
    borderRadius: 7,
    borderWidth: 1,
    overflow: "hidden",
  },
  comicHeaderMeta: {
    flex: 1,
    minWidth: 0,
    gap: 3,
  },
  comicTitle: {
    fontSize: 16,
    lineHeight: 21,
    fontWeight: "600",
  },
  comicBadge: {
    fontSize: 13,
    lineHeight: 18,
    fontVariant: ["tabular-nums"],
  },
  divider: {
    height: StyleSheet.hairlineWidth,
    marginVertical: 2,
  },
  actionRow: {
    minHeight: 48,
    borderRadius: 12,
    paddingHorizontal: 14,
    flexDirection: "row",
    alignItems: "center",
    gap: 12,
  },
  actionText: {
    fontSize: 15,
    fontWeight: "500",
  },
  subHeader: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
  },
  backButton: {
    width: 44,
    height: 44,
    borderRadius: 12,
    alignItems: "center",
    justifyContent: "center",
    marginLeft: -10,
  },
  subHeaderTitle: {
    fontSize: 17,
    lineHeight: 22,
    fontWeight: "600",
  },
  folderList: {
    maxHeight: 210,
  },
  folderListContent: {
    gap: 8,
    paddingVertical: 2,
  },
  folderRow: {
    minHeight: 46,
    borderRadius: 11,
    borderWidth: 1,
    paddingRight: 14,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 10,
  },
  folderRowLabel: {
    flex: 1,
    fontSize: 15,
    fontWeight: "500",
  },
  newFolderHeading: {
    fontSize: 12,
    fontWeight: "600",
    textTransform: "uppercase",
    letterSpacing: 0.4,
  },
  newFolderRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
  },
  newFolderInputBox: {
    flex: 1,
    minHeight: 46,
    borderRadius: 12,
    borderWidth: 1,
    paddingHorizontal: 12,
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
  },
  newFolderInput: {
    flex: 1,
    fontSize: 15,
    paddingVertical: 10,
  },
  createButton: {
    minHeight: 46,
    minWidth: 80,
    borderRadius: 12,
    paddingHorizontal: 16,
    alignItems: "center",
    justifyContent: "center",
  },
  createButtonText: {
    fontSize: 14,
    fontWeight: "600",
  },
  confirmHeader: {
    flexDirection: "row",
    alignItems: "flex-start",
    gap: 12,
    paddingVertical: 4,
  },
  dangerIconWell: {
    width: 44,
    height: 44,
    borderRadius: 12,
    alignItems: "center",
    justifyContent: "center",
  },
  confirmCopy: {
    flex: 1,
    gap: 4,
  },
  confirmBody: {
    fontSize: 14,
    lineHeight: 20,
  },
  confirmFileName: {
    fontSize: 14,
    fontWeight: "600",
    marginTop: 2,
  },
  confirmActions: {
    flexDirection: "row",
    gap: 10,
    marginTop: 6,
  },
  confirmButtonSlot: {
    flex: 1,
  },
  confirmButton: {
    minHeight: 48,
    borderRadius: 12,
    alignItems: "center",
    justifyContent: "center",
  },
  confirmButtonText: {
    fontSize: 15,
    fontWeight: "600",
  },
  errorText: {
    fontSize: 13,
    lineHeight: 18,
    marginTop: 8,
  },
})
