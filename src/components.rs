// Core components for the Oxidized image editing framework

use bevy::prelude::*;
use imbl::Vector;

// ============================================================================
// BRUSH AND STROKE DATA
// ============================================================================

/// Brush tip shapes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrushTip {
    #[default]
    Round,
    Square,
    Triangle,
}

/// Stroke modes for path-based painting
/// - Sampled: Dense stamps along interpolated path (classic approach)
/// - Swept: Continuous parallelogram coverage between positions (smoother)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StrokeMode {
    #[default]
    Sampled,  // Dense stamps along path - good for textured brushes
    Swept,    // Parallelogram sweep between positions - smoother lines
}

/// Brush dynamics for pressure/velocity sensitivity
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrushDynamics {
    pub pressure_sensitivity: f32,
    pub velocity_sensitivity: f32,
    pub tilt_sensitivity: f32,
}

impl Default for BrushDynamics {
    fn default() -> Self {
        BrushDynamics {
            pressure_sensitivity: 0.7,
            velocity_sensitivity: 0.5,
            tilt_sensitivity: 0.3,
        }
    }
}

/// A point in a stroke with pressure/velocity data
#[derive(Debug, Clone)]
pub struct StrokePoint {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
    pub velocity: f32,
    pub tilt_x: f32,
    pub tilt_y: f32,
}

/// A complete brush stroke
#[derive(Debug, Clone)]
pub struct BrushStroke {
    pub brush: Brush,
    pub points: Vector<StrokePoint>,
    pub layer_index: usize,
}

impl BrushStroke {
    pub fn new(brush: Brush, layer_index: usize) -> Self {
        BrushStroke {
            brush,
            points: Vector::new(),
            layer_index,
        }
    }

    pub fn add_point(mut self, point: StrokePoint) -> Self {
        self.points.push_back(point);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }
}

#[derive(Component, Clone, Debug)]
pub struct Brush {
    pub size: f32,
    pub hardness: f32,
    pub opacity: f32,
    pub spacing: f32,
    pub dynamics: BrushDynamics,
    pub color: [u8; 4],
    pub tip_shape: BrushTip,
    pub stroke_mode: StrokeMode,  // Sampled vs Swept path interpolation
    pub wet_on_wet: bool,         // If true, stroke mask persists (opacity builds up)
    pub softness_sigma: f32,      // Gaussian width for soft brushes (0.1-1.0, smaller = tighter)
    pub softness_blend: f32,      // Blend factor for softness falloff (0.0-1.0, higher = more falloff)
}

impl Default for Brush {
    fn default() -> Self {
        Brush {
            size: 10.0,
            hardness: 0.8,
            opacity: 1.0,
            spacing: 0.1,
            dynamics: BrushDynamics::default(),
            color: [0, 0, 0, 255],
            tip_shape: BrushTip::Round,
            stroke_mode: StrokeMode::default(),
            wet_on_wet: false,
            softness_sigma: 0.35,  // Default gaussian width
            softness_blend: 0.5,   // Default blend strength
        }
    }
}

// ============================================================================
// LAYER DATA
// ============================================================================

/// Simplified blend modes for layer compositing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
}

/// Layer properties component
#[derive(Component, Clone)]
pub struct ImageLayerECS {
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub visible: bool,
    pub name: String,
    pub parent: Option<Entity>,
    pub mask: Option<Entity>,
}

impl Default for ImageLayerECS {
    fn default() -> Self {
        ImageLayerECS {
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            visible: true,
            name: "Layer 1".to_string(),
            parent: None,
            mask: None,
        }
    }
}

/// Image pixel data buffer
#[derive(Clone, Component)]
pub struct ImageBuffer {
    pub width: u32,
    pub height: u32,
    pub channels: u8,
    pub data: Vector<u8>,
}

impl ImageBuffer {
    /// Create a new white image buffer (for initial canvas layer)
    pub fn new(width: u32, height: u32) -> Self {
        let channels = 4;
        let pixel_count = (width as usize) * (height as usize);
        let data = Vector::from_iter(
            (0..pixel_count).flat_map(|_| [255u8, 255, 255, 255])
        );
        ImageBuffer { width, height, channels, data }
    }

    /// Create a new transparent image buffer (for additional layers)
    pub fn new_transparent(width: u32, height: u32) -> Self {
        let channels = 4;
        let pixel_count = (width as usize) * (height as usize);
        let data = Vector::from_iter(
            (0..pixel_count).flat_map(|_| [0u8, 0, 0, 0])
        );
        ImageBuffer { width, height, channels, data }
    }

    pub fn from_raw(width: u32, height: u32, data: Vec<u8>) -> Self {
        ImageBuffer { width, height, channels: 4, data: Vector::from(data) }
    }
}

// ============================================================================
// SELECTION
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub enum SelectionType {
    Lasso,
}

#[derive(Component, Debug, Clone)]
pub struct Selection {
    pub selection_type: SelectionType,
    pub bounds: Rect,
    pub mask: Option<Vector<u8>>,
    pub polygon_points: Vector<Vec2>,
}

impl Default for Selection {
    fn default() -> Self {
        Selection {
            selection_type: SelectionType::Lasso,
            bounds: Rect::default(),
            mask: None,
            polygon_points: Vector::new(),
        }
    }
}

impl Selection {
    pub fn with_bounds(bounds: Rect) -> Self {
        Selection {
            selection_type: SelectionType::Lasso,
            bounds,
            mask: None,
            polygon_points: Vector::new(),
        }
    }

    pub fn with_polygon(points: Vector<Vec2>) -> Self {
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;

        for p in &points {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }

        Selection {
            selection_type: SelectionType::Lasso,
            bounds: Rect::new(min_x, min_y, max_x - min_x, max_y - min_y),
            mask: None,
            polygon_points: points,
        }
    }

    /// Check if a point is inside the selection using ray casting algorithm
    pub fn contains_point(&self, point: Vec2) -> bool {
        if self.polygon_points.is_empty() {
            return self.bounds.contains(point);
        }

        let mut inside = false;
        let n = self.polygon_points.len();
        let mut j = n - 1;

        for i in 0..n {
            let pi = &self.polygon_points[i];
            let pj = &self.polygon_points[j];

            if ((pi.y > point.y) != (pj.y > point.y))
                && (point.x < (pj.x - pi.x) * (point.y - pi.y) / (pj.y - pi.y) + pi.x)
            {
                inside = !inside;
            }
            j = i;
        }

        inside
    }
}

// ============================================================================
// TOOL SYSTEM
// ============================================================================

/// Core tools for the drawing app
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ToolType {
    /// Collision-based brush using sprite intersection
    Brush,
    /// Collision-based eraser using sprite intersection
    Eraser,
    /// Path-based brush using screen-to-canvas coordinate conversion
    PathBrush,
    /// Path-based eraser using screen-to-canvas coordinate conversion
    PathEraser,
    Move,
    Zoom,
    Rotate,
    Reflect,
    ColorPicker,
    LassoSelection,
}

#[derive(Component)]
pub struct ActiveTool {
    pub tool_type: ToolType,
}

#[derive(Component)]
pub struct ToolButton {
    pub tool_type: ToolType,
}

// ============================================================================
// UI MARKER COMPONENTS
// ============================================================================

/// Marker component for the main UI root node
#[derive(Component)]
pub struct UiRoot;

/// Resource flag - set to true when mouse is over UI, blocks canvas painting
#[derive(Resource, Default)]
pub struct UiInteractionBlocker {
    pub blocking: bool,
}

#[derive(Component)]
pub struct TransparentViewportArea;

/// Marker for the left UI panel (tools, layers, brush settings)
#[derive(Component)]
pub struct LeftPanel;

/// Container for the layer list UI
#[derive(Component)]
pub struct LayerListContainer;

/// Individual layer UI item
#[derive(Component)]
pub struct LayerUIItem {
    pub layer_entity: Entity,
}

/// Layer thumbnail with cached texture
#[derive(Component)]
pub struct LayerThumbnail {
    pub layer_entity: Entity,
    pub texture_handle: Handle<Image>,
}

// ============================================================================
// LAYER ACTION BUTTONS
// ============================================================================

#[derive(Component)]
pub struct AddLayerButton;

#[derive(Component)]
pub struct DeleteLayerButton {
    pub layer_entity: Entity,
}

#[derive(Component)]
pub struct MoveLayerUpButton {
    pub layer_entity: Entity,
}

#[derive(Component)]
pub struct MoveLayerDownButton {
    pub layer_entity: Entity,
}

#[derive(Component)]
pub struct MergeButton;

#[derive(Component)]
pub struct DuplicateButton;

#[derive(Component)]
pub struct LayerVisibilityButton {
    pub layer_entity: Entity,
}

#[derive(Component)]
pub struct LayerOpacitySlider {
    pub layer_entity: Entity,
    pub is_dragging: bool,
    pub drag_start_x: f32,
    pub current_value: f32,
}

#[derive(Component)]
pub struct LayerBlendModeDropdown {
    pub layer_entity: Entity,
    pub is_open: bool,
}

// ============================================================================
// BRUSH CONTROL BUTTONS
// ============================================================================

#[derive(Component)]
pub struct BrushSizeSlider;

#[derive(Component)]
pub struct BrushSizeSliderFill;

#[derive(Component)]
pub struct BrushSizeSliderText;

#[derive(Component)]
pub struct BrushHardnessSlider;

#[derive(Component)]
pub struct BrushHardnessSliderFill;

#[derive(Component)]
pub struct BrushHardnessSliderText;

#[derive(Component)]
pub struct BrushOpacitySlider;

#[derive(Component)]
pub struct BrushOpacitySliderFill;

#[derive(Component)]
pub struct BrushOpacitySliderText;

#[derive(Component)]
pub struct BrushSigmaSlider;

#[derive(Component)]
pub struct BrushSigmaSliderFill;

#[derive(Component)]
pub struct BrushSigmaSliderText;

#[derive(Component)]
pub struct BrushBlendSlider;

#[derive(Component)]
pub struct BrushBlendSliderFill;

#[derive(Component)]
pub struct BrushBlendSliderText;

#[derive(Component)]
pub struct ColorPickerButton;

#[derive(Component)]
pub struct BrushShapeButton;

#[derive(Component)]
pub struct StrokeModeButton;

#[derive(Component)]
pub struct StrokeModeButtonText;

#[derive(Component)]
pub struct WetOnWetCheckbox;

#[derive(Component)]
pub struct WetOnWetCheckboxMark;

// ============================================================================
// COLOR PICKER POPUP
// ============================================================================

/// Marker for the color picker popup overlay
#[derive(Component)]
pub struct ColorPickerPopup;

/// The color wheel area (hue/saturation)
#[derive(Component)]
pub struct ColorWheelArea;

/// The value/brightness slider
#[derive(Component)]
pub struct ColorValueSlider;

/// Preview of the selected color
#[derive(Component)]
pub struct ColorPreview;

/// Apply button in color picker
#[derive(Component)]
pub struct ColorPickerApply;

/// Cancel button in color picker
#[derive(Component)]
pub struct ColorPickerCancel;

// ============================================================================
// COLOR HISTORY
// ============================================================================

#[derive(Component)]
pub struct ColorHistoryContainer;

#[derive(Component)]
pub struct ColorHistoryButton {
    pub color: [u8; 4],
}

// ============================================================================
// FILE/CANVAS CONTROL BUTTONS
// ============================================================================

#[derive(Component)]
pub struct SaveButton;

#[derive(Component)]
pub struct LoadButton;

#[derive(Component)]
pub struct ExportButton;

#[derive(Component)]
pub struct OpenImageButton;

#[derive(Component)]
pub struct UndoButton;

#[derive(Component)]
pub struct RedoButton;

#[derive(Component)]
pub struct ZoomInButton;

#[derive(Component)]
pub struct ZoomOutButton;

#[derive(Component)]
pub struct GridToggleButton;

#[derive(Component)]
pub struct ReflectHorizontalButton;

#[derive(Component)]
pub struct ReflectVerticalButton;

#[derive(Component)]
pub struct CanvasRotationSlider;

/// Quick color swatch button in the top bar
#[derive(Component)]
pub struct QuickColorButton(pub Color);

/// Container for the color swatch dropdown
#[derive(Component)]
pub struct ColorSwatchDropdown;

/// The main color swatch display (shows current color)
#[derive(Component)]
pub struct ColorSwatchDisplay;

/// The chevron/arrow button to open the dropdown
#[derive(Component)]
pub struct ColorSwatchChevron;

/// The dropdown palette container (hidden by default)
#[derive(Component)]
pub struct ColorSwatchPalette;

/// A color option in the palette dropdown
#[derive(Component)]
pub struct ColorSwatchOption(pub Color);

// ============================================================================
// BRUSH SHAPE DROPDOWN
// ============================================================================

/// Container for the brush shape dropdown
#[derive(Component)]
pub struct BrushShapeDropdown;

/// The current shape display (shows selected shape icon)
#[derive(Component)]
pub struct BrushShapeDisplay;

/// The chevron/arrow button to open the shape dropdown
#[derive(Component)]
pub struct BrushShapeChevron;

/// The dropdown palette container for brush shapes (hidden by default)
#[derive(Component)]
pub struct BrushShapePalette;

/// A brush shape option in the palette dropdown
#[derive(Component)]
pub struct BrushShapeOption(pub BrushTip);

// ============================================================================
// SELECTION OVERLAY
// ============================================================================

#[derive(Component)]
pub struct SelectionOverlay;

// ============================================================================
// BRUSH CURSOR
// ============================================================================

/// Marker for the brush cursor indicator (circle showing brush size)
#[derive(Component)]
pub struct BrushCursor;

/// Resource holding brush shape textures
#[derive(Resource)]
pub struct BrushShapeTextures {
    pub round: Handle<Image>,
    pub square: Handle<Image>,
    pub triangle: Handle<Image>,
}

// ============================================================================
// TOAST NOTIFICATION COMPONENTS
// ============================================================================

/// Marker for the toast container (positioned bottom-right)
#[derive(Component)]
pub struct ToastContainer;

/// Marker for individual toast UI elements
#[derive(Component)]
pub struct ToastUI {
    pub created_at: f32,
    pub duration_secs: f32,
}

// ============================================================================
// CANVAS
// ============================================================================

#[derive(Component)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub zoom: f32,
    pub rotation: f32,
    pub offset: Vec2,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl Default for Canvas {
    fn default() -> Self {
        Canvas {
            width: 800,
            height: 800,
            zoom: 1.0,
            rotation: 0.0,
            offset: Vec2::ZERO,
            flip_x: false,
            flip_y: false,
        }
    }
}

#[derive(Component)]
pub struct CanvasBackground;

/// Global canvas size resource - all canvas/layer creation should source from this
#[derive(Resource, Clone, Copy)]
pub struct CanvasSize {
    pub width: u32,
    pub height: u32,
}

impl Default for CanvasSize {
    fn default() -> Self {
        Self {
            width: 800,
            height: 800,
        }
    }
}

#[derive(Resource, Default)]
pub struct ImageState {
    pub layers: Vec<Entity>,
    pub active_layer: Option<Entity>,
    pub last_saved: Option<Vec<Entity>>,
}

#[derive(Resource, Default)]
pub struct SelectionState {
    pub active_selection: Option<Selection>,
    pub is_selecting: bool,
    pub selection_start: Option<Vec2>,
}
