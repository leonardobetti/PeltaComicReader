'use client'

import * as Dialog from '@radix-ui/react-dialog'
import { X } from 'lucide-react'
import { AnimatePresence, motion } from 'motion/react'
import { useState } from 'react'

const transition = { duration: 0.2, ease: 'easeOut' } as const

const paragraphs = [
  'Pelta CBR is built by a human maintainer who uses generative AI as a development tool. The maintainer decides what gets built, reviews the results, tests every release and signs off on everything that ships. The app itself contains no AI and makes no requests to AI services.',
  'Bug reports and pull requests are welcome whether or not AI tools were involved, and everything merged is reviewed by a person.',
]

export function AiNoticeModal({ className }: { className?: string }) {
  const [open, setOpen] = useState(false)

  return (
    <Dialog.Root open={open} onOpenChange={setOpen}>
      <Dialog.Trigger className={className}>AI notice</Dialog.Trigger>

      <AnimatePresence>
        {open && (
          <Dialog.Portal forceMount>
            <Dialog.Overlay asChild forceMount>
              <motion.div
                className="fixed inset-0 z-[60] bg-black/50 backdrop-blur-sm"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                transition={transition}
              />
            </Dialog.Overlay>

            <div className="pointer-events-none fixed inset-0 z-[60] flex items-center justify-center p-4">
              <Dialog.Content asChild forceMount>
                <motion.div
                  className="pointer-events-auto relative max-h-[calc(100dvh-2rem)] w-full max-w-lg overflow-y-auto rounded-2xl bg-white p-6 text-neutral-900 shadow-2xl shadow-black/30 sm:p-8 dark:bg-zinc-900 dark:text-zinc-50 dark:ring-1 dark:ring-white/10"
                  initial={{ opacity: 0, scale: 0.96 }}
                  animate={{ opacity: 1, scale: 1 }}
                  exit={{ opacity: 0, scale: 0.96 }}
                  transition={transition}
                >
                  <Dialog.Close
                    aria-label="Close"
                    className="absolute top-4 right-4 inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-full text-neutral-500 transition-colors hover:bg-neutral-100 hover:text-neutral-900 dark:text-zinc-400 dark:hover:bg-white/10 dark:hover:text-white"
                  >
                    <X className="h-5 w-5" aria-hidden="true" />
                  </Dialog.Close>

                  <Dialog.Title className="fl-text-xl/2xl pr-10 font-bold font-heading">
                    AI notice
                  </Dialog.Title>

                  <Dialog.Description asChild>
                    <div className="mt-4 space-y-3">
                      {paragraphs.map((paragraph) => (
                        <p
                          key={paragraph}
                          className="fl-text-base/lg text-pretty text-neutral-600 leading-7 dark:text-zinc-400"
                        >
                          {paragraph}
                        </p>
                      ))}
                    </div>
                  </Dialog.Description>
                </motion.div>
              </Dialog.Content>
            </div>
          </Dialog.Portal>
        )}
      </AnimatePresence>
    </Dialog.Root>
  )
}
