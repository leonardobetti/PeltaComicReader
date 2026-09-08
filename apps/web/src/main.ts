import './style.css'

const app = document.querySelector<HTMLDivElement>('#app')!

app.innerHTML = `
  <div class="container">
    <div class="drop-zone" id="dropZone">
      <div class="drop-content">
        <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20" />
          <path d="M8 7h6" />
          <path d="M8 11h8" />
        </svg>
        <h1>Pelta Comic Reader</h1>
        <p>Drop a comic file here or click to browse</p>
        <p class="formats">Supports: CBZ/ZIP, PDF</p>
        <p class="note">CBR support coming soon</p>
        <input type="file" id="fileInput" accept=".cbz,.zip,.pdf" hidden />
      </div>
    </div>
    <div id="reader" class="reader hidden">
      <div class="toolbar">
        <button id="closeBtn">✕ Close</button>
        <span id="pageInfo"></span>
        <div class="controls">
          <button id="prevBtn">‹ Prev</button>
          <button id="nextBtn">Next ›</button>
        </div>
      </div>
      <div id="pageContainer" class="page-container"></div>
    </div>
  </div>
`

const dropZone = document.getElementById('dropZone')!
const fileInput = document.getElementById('fileInput') as HTMLInputElement
const reader = document.getElementById('reader')!
const pageContainer = document.getElementById('pageContainer')!
const pageInfo = document.getElementById('pageInfo')!
const closeBtn = document.getElementById('closeBtn')!
const prevBtn = document.getElementById('prevBtn')!
const nextBtn = document.getElementById('nextBtn')!

let currentPages: string[] = []
let currentPage = 0

// Drop zone click
dropZone.addEventListener('click', () => fileInput.click())

// File input
fileInput.addEventListener('change', (e) => {
  const file = (e.target as HTMLInputElement).files?.[0]
  if (file) loadFile(file)
})

// Drag and drop
dropZone.addEventListener('dragover', (e) => {
  e.preventDefault()
  dropZone.classList.add('dragover')
})

dropZone.addEventListener('dragleave', () => {
  dropZone.classList.remove('dragover')
})

dropZone.addEventListener('drop', (e) => {
  e.preventDefault()
  dropZone.classList.remove('dragover')
  const file = e.dataTransfer?.files[0]
  if (file) loadFile(file)
})

// Navigation
closeBtn.addEventListener('click', closeReader)
prevBtn.addEventListener('click', () => goToPage(currentPage - 1))
nextBtn.addEventListener('click', () => goToPage(currentPage + 1))

document.addEventListener('keydown', (e) => {
  if (!reader.classList.contains('hidden')) {
    if (e.key === 'Escape') closeReader()
    if (e.key === 'ArrowLeft') goToPage(currentPage - 1)
    if (e.key === 'ArrowRight') goToPage(currentPage + 1)
  }
})

async function loadFile(file: File) {
  const ext = file.name.toLowerCase().split('.').pop()
  
  if (ext === 'pdf') {
    await loadPDF(file)
  } else if (ext === 'zip' || ext === 'cbz') {
    await loadZIP(file)
  } else {
    alert('Unsupported format. Please use CBZ/ZIP or PDF.')
    return
  }
  
  if (currentPages.length > 0) {
    dropZone.classList.add('hidden')
    reader.classList.remove('hidden')
    goToPage(0)
  }
}

async function loadZIP(file: File) {
  try {
    const JSZip = (await import('jszip')).default
    const zip = await JSZip.loadAsync(file)
    
    const imageFiles = Object.keys(zip.files)
      .filter(name => /\.(jpg|jpeg|png|gif|webp)$/i.test(name))
      .sort((a, b) => a.localeCompare(b, undefined, { numeric: true, sensitivity: 'base' }))
    
    currentPages = []
    for (const name of imageFiles) {
      const blob = await zip.file(name)!.async('blob')
      currentPages.push(URL.createObjectURL(blob))
    }
  } catch (err) {
    console.error('Failed to load ZIP:', err)
    alert('Failed to load ZIP file')
  }
}

async function loadPDF(file: File) {
  try {
    const pdfjsLib = await import('pdfjs-dist')
    pdfjsLib.GlobalWorkerOptions.workerSrc = `https://cdn.jsdelivr.net/npm/pdfjs-dist@${pdfjsLib.version}/build/pdf.worker.min.mjs`
    
    const arrayBuffer = await file.arrayBuffer()
    const pdf = await pdfjsLib.getDocument({ data: arrayBuffer }).promise
    
    currentPages = []
    for (let i = 1; i <= pdf.numPages; i++) {
      const page = await pdf.getPage(i)
      const viewport = page.getViewport({ scale: 2.0 })
      const canvas = document.createElement('canvas')
      const context = canvas.getContext('2d')!
      canvas.width = viewport.width
      canvas.height = viewport.height
      
      await page.render({ canvasContext: context, viewport }).promise
      currentPages.push(canvas.toDataURL())
    }
  } catch (err) {
    console.error('Failed to load PDF:', err)
    alert('Failed to load PDF file')
  }
}

function goToPage(page: number) {
  if (page < 0 || page >= currentPages.length) return
  
  currentPage = page
  pageContainer.innerHTML = `<img src="${currentPages[page]}" alt="Page ${page + 1}" />`
  pageInfo.textContent = `Page ${page + 1} / ${currentPages.length}`
  
  prevBtn.disabled = page === 0
  nextBtn.disabled = page === currentPages.length - 1
}

function closeReader() {
  reader.classList.add('hidden')
  dropZone.classList.remove('hidden')
  currentPages.forEach(url => URL.revokeObjectURL(url))
  currentPages = []
  currentPage = 0
  pageContainer.innerHTML = ''
  fileInput.value = ''
}
