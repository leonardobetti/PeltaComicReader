import { DeviceMockup } from '@/components/device-mockup'
import { Features } from '@/components/features'
import { Footer } from '@/components/footer'
import { Header } from '@/components/header'
import { Hero } from '@/components/hero'
import { InstallModal } from '@/components/install-modal'
import { KoFi } from '@/components/kofi'
import { Manifesto } from '@/components/manifesto'
import { WebApp } from '@/components/web-app'
import { getDownloads } from '@/lib/releases'

export default async function Page() {
  const downloads = await getDownloads()

  return (
    <main>
      <Header />
      <Hero />
      <DeviceMockup />
      <Features />
      <WebApp />
      <Manifesto />
      <KoFi />
      <Footer />
      <InstallModal downloads={downloads} />
    </main>
  )
}
