import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

interface AppNetworkTraffic {
  process_id: number;
  app_name: string;
  destination_ip: string;
  destination_country: string;
  live_speed_kbps: number;
  is_blocked: boolean;
  icon_path: string;
}

export default function App() {
  const [trafficData, setTrafficData] = useState<AppNetworkTraffic[]>([]);
  const [bandwidthHistory, setBandwidthHistory] = useState<number[]>(Array(50).fill(0));

  useEffect(() => {
    // Initial fetch
    invoke<AppNetworkTraffic[]>('get_traffic_data').then((data) => {
      setTrafficData(data);
    }).catch(console.error);

    // Listen for live updates emitted by Rust
    const unlisten = listen<AppNetworkTraffic[]>('traffic-update', (event) => {
      setTrafficData(event.payload);
      
      const totalSpeed = event.payload.reduce((acc, curr) => acc + (curr.is_blocked ? 0 : curr.live_speed_kbps), 0);
      setBandwidthHistory(prev => [...prev.slice(1), totalSpeed]);
    });

    return () => {
      unlisten.then(f => f());
    };
  }, []);

  const handleToggleBlock = async (pid: number, currentBlockedState: boolean) => {
    try {
      await invoke('toggle_block_status', { pid, block: !currentBlockedState });
      
      // Optimistic UI update
      setTrafficData(prev => 
        prev.map(app => 
          app.process_id === pid ? { ...app, is_blocked: !currentBlockedState } : app
        )
      );
    } catch (error) {
      console.error('Failed to toggle block status', error);
    }
  };

  // SVG Sparkline calculation for total bandwidth
  const minBandwidth = 0;
  const maxBandwidth = Math.max(...bandwidthHistory, 10);
  const sparklinePoints = bandwidthHistory.map((val, i) => {
    const x = (i / (bandwidthHistory.length - 1)) * 100;
    const y = 100 - ((val - minBandwidth) / (maxBandwidth - minBandwidth)) * 100;
    return `${x},${y}`;
  }).join(' ');

  return (
    <div className="min-h-screen bg-[#0a0a0a] text-[#f5f5f7] font-sans antialiased p-8 selection:bg-blue-500/30">
      <div className="max-w-4xl mx-auto space-y-12">
        {/* Header & Graph */}
        <div className="space-y-6">
          <div className="flex items-center justify-between">
            <h1 className="text-3xl font-semibold tracking-tight">Network Activity</h1>
            <span className="text-sm font-medium text-blue-400 bg-blue-500/10 px-3 py-1 rounded-full border border-blue-500/20">
              Live Monitoring
            </span>
          </div>

          <div className="h-28 w-full bg-[#1c1c1e] mb-4 rounded-2xl p-4 overflow-hidden relative border border-white/5">
            <div className="flex justify-between items-center mb-2 z-10 relative">
              <span className="text-xs text-white/40 uppercase tracking-widest font-semibold">Total Bandwidth</span>
              <span className="text-xs font-mono text-white/70">{bandwidthHistory[bandwidthHistory.length - 1].toFixed(1)} KB/s</span>
            </div>
            <div className="absolute inset-0 bg-gradient-to-t from-blue-500/5 to-transparent opacity-70 pointer-events-none" />
            <svg viewBox="0 -10 100 120" preserveAspectRatio="none" className="w-full h-full overflow-visible absolute top-0 left-0 pt-8 pb-4 px-2">
              <polyline
                fill="none"
                stroke="#3b82f6"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                points={sparklinePoints}
                className="drop-shadow-[0_0_8px_rgba(59,130,246,0.6)]"
              />
            </svg>
          </div>
        </div>

        {/* Dashboard Table */}
        <div className="bg-[#1c1c1e] rounded-3xl border border-white/5 overflow-hidden shadow-2xl">
          <div className="p-6">
            <h2 className="text-xl font-medium tracking-tight mb-6 text-white/90">Active Connections</h2>
            <div className="space-y-3">
              {trafficData.map((app) => (
                <div 
                  key={app.process_id} 
                  className={`flex items-center justify-between p-4 rounded-2xl transition-all duration-300 ${
                    app.is_blocked ? 'bg-red-500/5 opacity-60 grayscale' : 'bg-white/5 hover:bg-white/10'
                  }`}
                >
                  <div className="flex items-center space-x-4 flex-1">
                    <div className="w-12 h-12 rounded-xl bg-gradient-to-br from-white/10 to-white/5 flex items-center justify-center border border-white/10 shadow-sm overflow-hidden flex-shrink-0">
                      {/* Placeholder for application icon. E.g., <img src={app.icon_path} className="w-full h-full object-cover" /> */}
                      <span className="text-xl font-bold text-white/80">{app.app_name.charAt(0)}</span>
                    </div>
                    <div>
                      <h3 className="font-semibold text-white tracking-tight text-lg">{app.app_name}</h3>
                      <div className="flex items-center text-xs text-white/50 space-x-2 mt-0.5 font-medium">
                        <span>{app.destination_ip}</span>
                        <span>&bull;</span>
                        <span>{app.destination_country}</span>
                        {/* Intelligent pill for Tracking/Telemetry */}
                        {app.app_name.toLowerCase().includes('telemetry') && (
                          <span className="text-orange-400 bg-orange-500/10 px-1.5 py-0.5 rounded text-[10px] uppercase tracking-wider ml-2 border border-orange-500/20">Data Collection</span>
                        )}
                      </div>
                    </div>
                  </div>

                  <div className="flex items-center space-x-8">
                    <div className="text-right w-24">
                      <div className="text-sm font-semibold tabular-nums tracking-tight">
                        {app.is_blocked ? 'Blocked' : app.live_speed_kbps.toFixed(1)} <span className="text-white/40 font-normal">{app.is_blocked ? '' : 'KB/s'}</span>
                      </div>
                    </div>
                    
                    {/* Toggle Switch */}
                    <button 
                      onClick={() => handleToggleBlock(app.process_id, app.is_blocked)}
                      className={`relative inline-flex h-6 w-11 items-center rounded-full transition-colors duration-300 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2 focus:ring-offset-[#1c1c1e] ${
                        app.is_blocked ? 'bg-white/10 border border-white/20' : 'bg-blue-500'
                      }`}
                    >
                      <span className="sr-only">Toggle Block State</span>
                      <span 
                        className={`inline-block h-4 w-4 transform rounded-full bg-white transition-transform duration-300 shadow-sm ${
                          app.is_blocked ? 'translate-x-[4px] bg-white/50' : 'translate-x-[22px]'
                        }`} 
                      />
                    </button>
                  </div>
                </div>
              ))}
              
              {trafficData.length === 0 && (
                <div className="text-center py-12 text-white/40 text-sm font-medium">
                  No active traffic connections detected.
                </div>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
