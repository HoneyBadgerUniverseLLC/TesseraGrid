import SwiftUI
@_silgen_name("tg_step") private func tgStep(_ cells: UnsafeMutablePointer<UInt8>, _ width: Int, _ height: Int)
@main struct TesseraGridApp: App { var body: some Scene { WindowGroup { GridScreen() } } }
struct GridScreen: View {
    let n = 36
    @State private var cells = GridScreen.starter()
    static func starter() -> [UInt8] {
        var grid = [UInt8](repeating: 0, count: 1296)
        for (x,y) in [(1,0),(2,1),(0,2),(1,2),(2,2)] { grid[(y+10)*36+x+10] = 1 }
        return grid
    }
    private var hasLife: Bool { cells.contains { $0 != 0 } }
    @State private var generation = 0
    @State private var running = false
    @State private var speed = 0.15
    @State private var lastCell: Int? = nil
    @State private var paint: UInt8 = 1
    @Environment(\.scenePhase) private var phase
    func step() { guard hasLife else { running = false; return }; cells.withUnsafeMutableBufferPointer { if let p = $0.baseAddress { tgStep(p, n, n) } }; generation += 1; if !hasLife { running = false } }
    func reset() { running = false; generation = 0; cells = Array(repeating: 0, count: n*n) }
    func glider() { reset(); cells = Self.starter() }
    var body: some View {
        VStack(spacing: 16) {
            Text("TesseraGrid").font(.largeTitle.bold())
            Text("Conway’s Game of Life").foregroundStyle(.secondary)
            GeometryReader { geo in
            Canvas { ctx, size in
                let w = size.width / CGFloat(n), h = size.height / CGFloat(n)
                for y in 0..<n { for x in 0..<n {
                    let rect = CGRect(x: CGFloat(x)*w, y: CGFloat(y)*h, width: w-0.7, height: h-0.7)
                    ctx.fill(Path(rect), with: .color(cells[y*n+x] == 0 ? .gray.opacity(0.16) : .green))
                }}
            }.aspectRatio(1, contentMode: .fit).contentShape(Rectangle()).gesture(DragGesture(minimumDistance: 0).onChanged { v in
                guard geo.size.width > 0, geo.size.height > 0, v.location.x >= 0, v.location.y >= 0, v.location.x < geo.size.width, v.location.y < geo.size.height else { return }
                let x = Int(v.location.x / geo.size.width * CGFloat(n)), y = Int(v.location.y / geo.size.height * CGFloat(n))
                let i = y*n+x
                if lastCell == nil { running = false; paint = cells[i] == 0 ? 1 : 0 }
                if lastCell != i { cells[i] = paint; lastCell = i }
            }.onEnded { _ in lastCell = nil })
            }.aspectRatio(1, contentMode: .fit)
            Text("Generation: \(generation)  •  Population: \(cells.filter { $0 != 0 }.count)").monospacedDigit()
            HStack { Button(running ? "Pause" : "Run") { if running { running = false } else { if !hasLife { glider() }; step(); running = hasLife } }; Button("Step") { running = false; step() }.disabled(!hasLife); Button("Clear", action: reset) }.buttonStyle(.borderedProminent)
            HStack { Button("Glider", action: glider); Button("Random") { reset(); cells = cells.map { _ in UInt8.random(in: 0...4) == 0 ? 1 : 0 } } }.buttonStyle(.bordered)
            Text(hasLife ? (running ? "Simulation running" : "Tap Run to start.") : "Empty grid. Draw cells or tap Run for a glider.").font(.footnote).foregroundStyle(.secondary)
            HStack { Text("Speed"); Slider(value: $speed, in: 0.03...0.8).accessibilityLabel("Step interval") }
            VStack(spacing: 3) {
                Text("Honey Badger Universe LLC").font(.footnote.weight(.semibold))
                Text("Open source • MIT License").font(.caption2)
            }.foregroundStyle(.secondary).multilineTextAlignment(.center).accessibilityElement(children: .combine)
        }.padding().task(id: running) { while running && !Task.isCancelled { try? await Task.sleep(for: .seconds(speed)); if running && !Task.isCancelled { step() } } }.onChange(of: phase) { _, p in if p != .active { running = false } }
    }
}
