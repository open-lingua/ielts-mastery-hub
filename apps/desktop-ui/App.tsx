import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import React from "react";
import { BrowserRouter, Route, Routes } from "react-router-dom";
import { Toaster as Sonner } from "@repo/ui/components/sonner";
import { Toaster } from "@repo/ui/components/toaster";
import { TooltipProvider } from "@repo/ui/components/tooltip";

class ErrorBoundary extends React.Component<{ children: React.ReactNode }, { error: Error | null }> {
  state = { error: null };
  static getDerivedStateFromError(error: Error) {
    return { error };
  }
  render() {
    if (this.state.error) {
      return (
        <div style={{ padding: 32, fontFamily: "monospace", color: "red" }}>
          <h2>App crashed</h2>
          <pre style={{ whiteSpace: "pre-wrap" }}>{(this.state.error as Error).message}</pre>
          <pre style={{ whiteSpace: "pre-wrap", fontSize: 12 }}>{(this.state.error as Error).stack}</pre>
        </div>
      );
    }
    return this.props.children;
  }
}

import { ThemeProvider } from "@repo/ui/contexts/ThemeContext";
import AdminDashboard from "@repo/app-shared/pages/admin/AdminDashboard";
import AiConfigurations from "@repo/app-shared/pages/admin/AiConfigurations";
import ContentLibrary from "@repo/app-shared/pages/admin/ContentLibrary";
import CreateContent from "@repo/app-shared/pages/admin/CreateContent";
import ImportDataset from "@repo/app-shared/pages/admin/ImportDataset";
import Dashboard from "@repo/app-shared/pages/Dashboard";
import ListeningModule from "@repo/app-shared/pages/ListeningModule";
import NotFound from "@repo/app-shared/pages/NotFound";
import ReadingModule from "@repo/app-shared/pages/ReadingModule";
import TestLibrary from "@repo/app-shared/pages/TestLibrary";
import WritingSimulator from "@repo/app-shared/pages/WritingSimulator";

const queryClient = new QueryClient();

const App = () => (
  <ErrorBoundary>
    <QueryClientProvider client={queryClient}>
      <ThemeProvider>
        <TooltipProvider>
          <Toaster />
          <Sonner />
          <BrowserRouter>
            <Routes>
              <Route path="/" element={<Dashboard />} />
              <Route path="/dashboard" element={<Dashboard />} />
              <Route path="/writing" element={<WritingSimulator />} />
              <Route path="/reading" element={<ReadingModule />} />
              <Route path="/listening" element={<ListeningModule />} />
              <Route path="/tests" element={<TestLibrary />} />
              <Route path="/admin" element={<AdminDashboard />} />
              <Route path="/admin/content" element={<ContentLibrary />} />
              <Route path="/admin/create" element={<CreateContent />} />
              <Route path="/admin/import" element={<ImportDataset />} />
              <Route path="/admin/ai-configurations" element={<AiConfigurations />} />
              <Route path="*" element={<NotFound />} />
            </Routes>
          </BrowserRouter>
        </TooltipProvider>
      </ThemeProvider>
    </QueryClientProvider>
  </ErrorBoundary>
);

export default App;
