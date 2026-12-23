import { mock } from "bun:test"

mock.module("react-native", () => ({
  useColorScheme: () => "light",
}))

mock.module("expo-modules-core", () => ({
  requireOptionalNativeModule: () => null,
  requireNativeModule: () => {
    throw new Error("native module unavailable in unit tests")
  },
}))
