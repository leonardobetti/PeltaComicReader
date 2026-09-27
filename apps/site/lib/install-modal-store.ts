import { create } from 'zustand'

type InstallModalState = {
  isOpen: boolean
  open: () => void
  close: () => void
  toggle: () => void
}

export const useInstallModal = create<InstallModalState>((set) => ({
  isOpen: false,
  open: () => set({ isOpen: true }),
  close: () => set({ isOpen: false }),
  toggle: () => set((state) => ({ isOpen: !state.isOpen })),
}))
