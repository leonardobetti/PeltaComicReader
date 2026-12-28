import { type ReactNode, useState } from "react"
import {
  type GestureResponderEvent,
  type Insets,
  Pressable,
  type PressableProps,
  type StyleProp,
  StyleSheet,
  type ViewStyle,
} from "react-native"
import Animated, {
  type AnimatedStyle,
  cubicBezier,
  useReducedMotion,
} from "react-native-reanimated"

type PressableScaleProps = Omit<PressableProps, "style" | "children"> & {
  children: ReactNode
  style?: StyleProp<ViewStyle>
  contentStyle?: StyleProp<ViewStyle>
  hitSlop?: number | Insets
  stopPropagation?: boolean
  disableScale?: boolean
}

export function PressableScale({
  children,
  style,
  contentStyle,
  hitSlop,
  stopPropagation = false,
  disableScale = false,
  disabled,
  onPress,
  onPressIn,
  onPressOut,
  ...rest
}: PressableScaleProps) {
  const [pressed, setPressed] = useState(false)
  const reducedMotion = useReducedMotion()

  const handlePress = (event: GestureResponderEvent) => {
    if (stopPropagation) {
      event.stopPropagation()
    }
    onPress?.(event)
  }

  const handlePressIn = (event: GestureResponderEvent) => {
    if (stopPropagation) {
      event.stopPropagation()
    }
    if (!disabled) {
      setPressed(true)
    }
    onPressIn?.(event)
  }

  const handlePressOut = (event: GestureResponderEvent) => {
    if (stopPropagation) {
      event.stopPropagation()
    }
    setPressed(false)
    onPressOut?.(event)
  }

  const shouldScale = !disableScale && !reducedMotion

  return (
    <Pressable
      {...rest}
      disabled={disabled}
      hitSlop={hitSlop}
      pressRetentionOffset={16}
      onPress={handlePress}
      onPressIn={handlePressIn}
      onPressOut={handlePressOut}
      style={style}
    >
      <Animated.View
        style={[
          shouldScale ? ANIMATED_PRESS_STYLE : undefined,
          pressed && shouldScale && styles.pressed,
          pressed && !shouldScale && styles.reducedPressed,
          disabled && styles.disabled,
          contentStyle,
        ]}
      >
        {children}
      </Animated.View>
    </Pressable>
  )
}

const ANIMATED_PRESS_STYLE: AnimatedStyle<ViewStyle> = {
  transform: [{ scale: 1 }],
  transitionProperty: "transform",
  transitionDuration: "120ms",
  transitionTimingFunction: cubicBezier(0.23, 1, 0.32, 1),
}

const styles = StyleSheet.create({
  pressed: {
    transform: [{ scale: 0.97 }],
  },
  reducedPressed: {
    opacity: 0.78,
  },
  disabled: {
    opacity: 0.45,
  },
})
