'use client'

import { ThemeProvider as NextThemesProvider } from 'next-themes'
import type { ComponentProps } from 'react'

// React 19 warns about <script> rendered on the client. The theme script only needs to
// run from the server HTML, so on the client it's marked as inert JSON.
const scriptProps =
  typeof window === 'undefined' ? undefined : ({ type: 'application/json' } as const)

export function ThemeProvider({ children, ...props }: ComponentProps<typeof NextThemesProvider>) {
  return (
    <NextThemesProvider scriptProps={scriptProps} {...props}>
      {children}
    </NextThemesProvider>
  )
}
