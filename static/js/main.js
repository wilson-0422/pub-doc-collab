document.addEventListener('DOMContentLoaded', function() {
    var deleteForms = document.querySelectorAll('form[data-confirm]');
    deleteForms.forEach(function(form) {
        form.addEventListener('submit', function(e) {
            if (!confirm('确定要执行此操作吗？')) {
                e.preventDefault();
            }
        });
    });

    var contentAreas = document.querySelectorAll('textarea[name="content"]');
    contentAreas.forEach(function(textarea) {
        textarea.addEventListener('keydown', function(e) {
            if (e.key === 'Tab') {
                e.preventDefault();
                var start = this.selectionStart;
                var end = this.selectionEnd;
                this.value = this.value.substring(0, start) + '    ' + this.value.substring(end);
                this.selectionStart = this.selectionEnd = start + 4;
            }
        });
    });

    var positionInput = document.getElementById('position');
    if (positionInput) {
        var contentArea = document.querySelector('textarea[name="content"]');
        if (contentArea) {
            contentArea.addEventListener('click', function() {
                positionInput.value = this.selectionStart;
            });
            contentArea.addEventListener('keyup', function() {
                positionInput.value = this.selectionStart;
            });
        }
    }
});
